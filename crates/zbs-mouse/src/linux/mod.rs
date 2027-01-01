mod focus;
mod keys;

use super::*;
use evdev::{
    AbsoluteAxisCode as Abs, AbsoluteAxisEvent, BusType, Device, EventType, InputEvent, KeyCode,
    RelativeAxisCode as Axis, UinputAbsSetup, uinput::VirtualDevice,
};
use signal_hook::consts::{SIGINT, SIGTERM};
use std::{io, os::fd::AsRawFd, time::Instant};
use zbs_core::{Decision, Phase, Router};

const POINTER_NAME: &str = "ZBS Mouse pointer";

fn qemu_tablet_name(name: &str) -> bool {
    matches!(name, "QEMU QEMU USB Tablet" | "QEMU USB Tablet")
}

fn button(code: u16) -> Option<Control> {
    match KeyCode(code) {
        KeyCode::BTN_MIDDLE => Some(Control::Middle),
        KeyCode::BTN_SIDE => Some(Control::Back),
        KeyCode::BTN_EXTRA => Some(Control::Forward),
        KeyCode::BTN_FORWARD => Some(Control::Extra(6)),
        KeyCode::BTN_BACK => Some(Control::Extra(7)),
        KeyCode::BTN_TASK => Some(Control::Extra(8)),
        _ => None,
    }
}

fn identify(path: String, d: &Device) -> Option<DeviceInfo> {
    let name = d.name().unwrap_or("Mouse");
    let axes = d.supported_relative_axes()?;
    let keys = d.supported_keys()?;
    // UTM sends uncaptured input to this absolute pointer. Exclude physical
    // tablets, touchpads, keyboards, composite input and our own output.
    let pointer = match d.supported_absolute_axes() {
        None => axes.contains(Axis::REL_X) && axes.contains(Axis::REL_Y),
        Some(abs) => {
            qemu_tablet_name(name)
                && d.input_id().bus_type() == BusType::BUS_USB
                && d.input_id().vendor() == 0x0627
                && d.input_id().product() == 0x0001
                && abs.iter().eq([Abs::ABS_X, Abs::ABS_Y])
        }
    };
    if name == POINTER_NAME
        || !pointer
        || !keys.contains(KeyCode::BTN_LEFT)
        || keys.iter().any(|k| !(0x110..=0x117).contains(&k.0))
    {
        return None;
    }
    let mut controls = keys.iter().filter_map(|k| button(k.0)).collect::<Vec<_>>();
    if axes.contains(Axis::REL_HWHEEL) || axes.contains(Axis::REL_HWHEEL_HI_RES) {
        controls.extend([Control::TiltLeft, Control::TiltRight]);
    }
    let id = format!(
        "{:04x}:{:04x}",
        d.input_id().vendor(),
        d.input_id().product()
    );
    Some(DeviceInfo {
        path,
        id,
        name: name.to_owned(),
        controls,
    })
}

pub fn devices() -> Result<Vec<DeviceInfo>> {
    let mut out = Vec::new();
    for entry in fs::read_dir("/sys/class/input")? {
        let entry = entry?;
        let name = entry.file_name();
        let Some(node) = name.to_str().filter(|s| s.starts_with("event")) else {
            continue;
        };
        let Ok(rel) = fs::read_to_string(entry.path().join("device/capabilities/rel")) else {
            continue;
        };
        if !u64::from_str_radix(rel.trim(), 16).is_ok_and(|n| n & 3 == 3)
            && !fs::read_to_string(entry.path().join("device/name"))
                .is_ok_and(|s| qemu_tablet_name(s.trim()))
        {
            continue;
        }
        let path = format!("/dev/input/{node}");
        if let Ok(d) = Device::open(&path)
            && let Some(info) = identify(path, &d)
        {
            out.push(info);
        }
    }
    out.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(out)
}

fn open(info: &DeviceInfo) -> Result<Device> {
    let device = Device::open(&info.path)?;
    ensure!(
        identify(info.path.clone(), &device).as_ref() == Some(info),
        "Device changed. Select the mouse again."
    );
    device.set_nonblocking(true)?;
    Ok(device)
}

fn wheel(e: &InputEvent) -> bool {
    e.event_type() == EventType::RELATIVE
        && matches!(Axis(e.code()), Axis::REL_HWHEEL | Axis::REL_HWHEEL_HI_RES)
}

fn watch(
    mut device: Device,
    stop: Arc<AtomicBool>,
    mut handle: impl FnMut(&[InputEvent]) -> Result<()>,
) -> Result<()> {
    let mut packet = Vec::new();
    let mut pollfd = libc::pollfd {
        fd: device.as_raw_fd(),
        events: libc::POLLIN,
        revents: 0,
    };
    while !stop.load(Ordering::Relaxed) {
        // SAFETY: poll receives one live pollfd and the device owns its fd for this loop.
        let ready = unsafe { libc::poll(&mut pollfd, 1, 100) };
        if ready < 0 {
            let err = io::Error::last_os_error();
            if err.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return Err(err.into());
        }
        if ready == 0 {
            continue;
        }
        ensure!(
            pollfd.revents & (libc::POLLHUP | libc::POLLERR | libc::POLLNVAL) == 0,
            "Mouse disconnected"
        );
        let events = match device.fetch_events() {
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => continue,
            result => result?,
        };
        for e in events {
            if e.event_type() == EventType::SYNCHRONIZATION && e.code() == 0 {
                handle(&packet)?;
                packet.clear();
            } else {
                ensure!(packet.len() < 4096, "Malformed input packet");
                packet.push(e);
            }
        }
    }
    Ok(())
}

pub fn probe(info: DeviceInfo, stop: Arc<AtomicBool>) -> Result<()> {
    let device = open(&info)?;
    println!("{} {} {}", info.path, info.id, info.name);
    watch(device, stop, |events| {
        for e in events {
            if e.event_type() == EventType::KEY
                && let Some(c) = button(e.code())
            {
                println!("{c} {}", e.value());
            } else if wheel(e) {
                println!("horizontal {}", e.value());
            } else if e.event_type() == EventType::RELATIVE && e.code() == Axis::REL_WHEEL.0 {
                println!("vertical {}", e.value());
            }
        }
        Ok(())
    })
}

pub fn run(session: Session, ready: impl FnOnce()) -> Result<()> {
    let Session {
        device: info,
        mouse,
        profile,
        stop,
    } = session;
    let focus = focus::Focus::new(profile)?;
    let input = open(&info)?;
    let mut builder = VirtualDevice::builder()
        .context("Cannot open /dev/uinput")?
        .name(POINTER_NAME)
        .with_properties(input.properties())?
        .with_keys(input.supported_keys().unwrap())?
        .with_relative_axes(input.supported_relative_axes().unwrap())?;
    if input.supported_absolute_axes().is_some() {
        for (axis, info) in input.get_absinfo()? {
            builder = builder.with_absolute_axis(&UinputAbsSetup::new(axis, info))?;
        }
    }
    let mut pointer = builder.build()?;
    drop(input);
    let mut keyboard = keys::create()?;
    let mut router = Router::default();
    let clock = Instant::now();
    // Let the desktop discover both outputs before taking exclusive access.
    std::thread::sleep(Duration::from_millis(250));
    // Open a fresh queue after registration. Events during setup already
    // reached the desktop and must never be replayed by the proxy.
    let mut input = open(&info)?;
    ensure!(
        input.get_key_state()?.iter().next().is_none(),
        "Release all buttons before starting"
    );
    if stop.load(Ordering::Relaxed) {
        return Ok(());
    }
    input.grab().context("Could not grab mouse")?;
    // A press may have reached the desktop between the state check and grab.
    // Give the device straight back so it also receives the release.
    ensure!(
        input.get_key_state()?.iter().next().is_none(),
        "Release all buttons before starting"
    );
    if input.supported_absolute_axes().is_some() {
        // QEMU reports only changed axes. Refresh the coordinates that may
        // have moved during discovery without replaying clicks or scrolls.
        let position = input
            .get_absinfo()?
            .map(|(axis, info)| AbsoluteAxisEvent::new(axis, info.value()).into())
            .collect::<Vec<_>>();
        pointer.emit(&position)?;
    }
    ready();
    let mut forwarded = Vec::new();
    watch(input, stop, |events| {
        forwarded.clear();
        let mut delivery_error = None;
        let mut route = |control, phase| {
            let selection =
                if delivery_error.is_none() && matches!(phase, Phase::Down | Phase::Scroll) {
                    focus.current().unwrap_or_else(|e| {
                        // Flush this entire frame before releasing the device.
                        delivery_error = Some(e);
                        None
                    })
                } else {
                    None
                };
            let layer = selection.as_ref().and_then(|s| s.layer);
            let binding = selection.and_then(|s| mouse.binding(&s.app, control, layer));
            router.route(
                control,
                phase,
                layer,
                binding.as_ref(),
                clock.elapsed(),
                |shortcut| match keys::send(&mut keyboard, shortcut, layer) {
                    Ok(()) => true,
                    Err(e) => {
                        delivery_error = Some(e.into());
                        false
                    }
                },
            )
        };
        // Some mice emit both legacy and high resolution wheel events in a frame.
        // Keep diagonal/vertical scrolling intact and handle horizontal movement once.
        let vertical = events.iter().any(|e| {
            e.event_type() == EventType::RELATIVE
                && matches!(Axis(e.code()), Axis::REL_WHEEL | Axis::REL_WHEEL_HI_RES)
                && e.value() != 0
        });
        let mut wheel_result = None;
        for e in events {
            let decision = match e.event_type() {
                EventType::KEY => match button(e.code()) {
                    Some(c) => route(
                        c,
                        match e.value() {
                            0 => Phase::Up,
                            1 => Phase::Down,
                            _ => Phase::Drag,
                        },
                    ),
                    None => Decision::Pass,
                },
                EventType::RELATIVE if !vertical && wheel(e) && e.value() != 0 => wheel_result
                    .get_or_insert_with(|| {
                        route(
                            Control::tilt(e.value() > 0, mouse.reverse_tilt),
                            Phase::Scroll,
                        )
                    })
                    .clone(),
                EventType::RELATIVE | EventType::ABSOLUTE => Decision::Pass,
                _ => continue,
            };
            if decision == Decision::Pass {
                forwarded.push(*e);
            }
        }
        if !forwarded.is_empty() {
            pointer.emit(&forwarded)?;
        }
        if let Some(e) = delivery_error {
            return Err(e);
        }
        Ok(())
    })
}

pub fn handle_signals(stop: &Arc<AtomicBool>) -> Result<()> {
    for signal in [SIGINT, SIGTERM] {
        signal_hook::flag::register(signal, Arc::clone(stop))?;
    }
    Ok(())
}
