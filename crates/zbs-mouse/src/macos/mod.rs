pub mod access;
#[cfg(feature = "ui")]
pub mod applications;
pub mod engine;
pub mod hardware;
mod hid;
pub mod input;
pub mod keys;
#[cfg(feature = "ui")]
pub mod menu;
#[cfg(feature = "ui")]
pub mod monitor;
#[cfg(feature = "ui")]
pub mod preferences;
#[cfg(feature = "ui")]
pub mod sparkle;
use super::*;
use objc2_foundation::NSBundle;

pub fn release_identity() -> bool {
    NSBundle::mainBundle()
        .bundleIdentifier()
        .is_some_and(|id| id.to_string() == "dev.romansalin.zbs-mouse")
}

pub fn config_path() -> Result<PathBuf> {
    let root = PathBuf::from(env::var_os("HOME").context("Set HOME or pass --config")?);
    let app = if release_identity() {
        "zbs-mouse"
    } else {
        "zbs-mouse-debug"
    };
    Ok(root.join(".config").join(app).join("config.json"))
}

pub fn devices() -> Result<Vec<DeviceInfo>> {
    Ok(hardware::scan()?.devices.into_values().collect())
}

pub fn handle_signals(stop: &Arc<AtomicBool>) -> Result<()> {
    use signal_hook::consts::{SIGINT, SIGTERM};
    for signal in [SIGINT, SIGTERM] {
        signal_hook::flag::register(signal, stop.clone())?;
    }
    Ok(())
}

pub fn run(session: Session, ready: impl FnOnce()) -> Result<()> {
    let mut config = Configuration::default();
    config.mice.insert(session.device.id, session.mouse);
    drive(
        config,
        session.profile.as_deref(),
        None,
        session.stop,
        ready,
    )
}

pub fn probe(device: DeviceInfo, stop: Arc<AtomicBool>) -> Result<()> {
    use std::io::{self, Write};
    let id = device.id;
    let label = id.clone();
    probe_output(
        stop,
        |events, stop| {
            drive(
                Configuration::default(),
                None,
                Some(&engine::Probe { id, events }),
                stop,
                || {},
            )
        },
        move |rx| {
            let mut out = io::stdout().lock();
            for control in rx {
                writeln!(out, "{label}  {control}")?;
            }
            Ok(())
        },
    )
}

fn drive(
    config: Configuration,
    fixed: Option<&str>,
    probe: Option<&engine::Probe>,
    stop: Arc<AtomicBool>,
    ready: impl FnOnce(),
) -> Result<()> {
    use objc2::{MainThreadMarker, rc::autoreleasepool};
    use objc2_core_foundation::{CFRunLoop, kCFRunLoopDefaultMode};
    use std::time::Instant;
    let main = MainThreadMarker::new().context("Run on the main thread")?;
    let mut engine = engine::Engine::new(main);
    let mut hardware = hardware::scan()?;
    let mut checked = Instant::now();
    let mut target = None;
    let mut last = None;
    let mut ready = Some(ready);
    while !stop.load(Ordering::Relaxed) {
        autoreleasepool(|_| -> Result<()> {
            let foreground = engine::foreground();
            let refresh = checked.elapsed() >= Duration::from_secs(3);
            if refresh {
                hardware = hardware::scan()?;
                checked = Instant::now();
            }
            if engine.take_pause() {
                bail!("Event tap disabled by the user.");
            }
            if refresh || target != foreground || last.is_none() {
                target = foreground;
                let state = engine.refresh(&config, &hardware, fixed, probe);
                if state == engine::State::Paused {
                    bail!("Event tap disabled by the user.");
                }
                if let engine::State::Unavailable(error) = &state {
                    bail!("{error}");
                }
                if matches!(state, engine::State::Running(_))
                    && let Some(started) = ready.take()
                {
                    started();
                }
                if last.as_ref() != Some(&state) {
                    eprintln!("{state:?}");
                    last = Some(state);
                }
            }
            let start = Instant::now();
            // SAFETY: default mode is a constant owned by CoreFoundation.
            CFRunLoop::run_in_mode(unsafe { kCFRunLoopDefaultMode }, 0.1, false);
            std::thread::sleep(Duration::from_millis(100).saturating_sub(start.elapsed()));
            Ok(())
        })?;
    }
    Ok(())
}

pub fn check_access(bundle: &str) {
    use objc2_app_kit::NSRunningApplication;
    use objc2_core_graphics::{CGEvent, CGPreflightPostEventAccess};
    use objc2_foundation::NSString;
    let allowed = access::allowed(bundle, false);
    println!(
        "App: {}",
        NSBundle::mainBundle()
            .bundleIdentifier()
            .map_or_else(|| "unbundled".into(), |s| s.to_string())
    );
    println!("Target access: {allowed}");
    println!("Event posting: {}", CGPreflightPostEventAccess());
    let result = if !allowed {
        "not authorized"
    } else if let Some(app) =
        NSRunningApplication::runningApplicationsWithBundleIdentifier(&NSString::from_str(bundle))
            .firstObject()
    {
        if let Some(tap) = engine::port(app.processIdentifier(), false, std::ptr::null_mut()) {
            let enabled = CGEvent::tap_is_enabled(&tap);
            tap.invalidate();
            if enabled { "enabled" } else { "disabled" }
        } else {
            "unavailable"
        }
    } else {
        "not running"
    };
    println!("Mouse tap: {result}");
}
