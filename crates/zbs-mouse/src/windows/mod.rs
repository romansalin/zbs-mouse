mod keys;

use super::*;
use std::{
    cell::RefCell,
    io,
    ptr::{null, null_mut},
    time::Instant,
};
use windows_sys::Win32::{
    Foundation::{
        CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HWND, LPARAM, LRESULT, WPARAM,
    },
    System::{
        LibraryLoader::GetModuleHandleW,
        Threading::{
            CreateMutexW, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
            QueryFullProcessImageNameW,
        },
    },
    UI::{Input::*, WindowsAndMessaging::*},
};
use zbs_core::{Decision, Phase, Router};

#[cfg(feature = "ui")]
pub fn fit_window(window: &slint::Window) {
    use windows_sys::Win32::{
        Foundation::POINT,
        Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint},
    };
    // Windows can cascade the first window beyond a small VM's taskbar.
    // Check the real monitor and DPI-scaled size after the window is shown.
    let slint::PhysicalPosition { x, y } = window.position();
    let size = window.size();
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: the monitor handle is borrowed and info lives through the call.
    unsafe {
        let monitor = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
        if GetMonitorInfoW(monitor, &mut info) == 0 {
            return;
        }
        let area = info.rcWork;
        if x + size.width as i32 > area.right
            || y + size.height as i32 + GetSystemMetrics(SM_CYCAPTION) > area.bottom
        {
            window.set_maximized(true);
        }
    }
}

#[cfg(feature = "ui")]
pub fn open_settings(path: PathBuf) -> Result<()> {
    use windows_sys::Win32::System::Console::{FreeConsole, GetConsoleProcessList};
    let mut pid = 0;
    // Only detach the private console created by Explorer. Leave the user's
    // terminal attached for CLI diagnostics.
    let detached = unsafe { GetConsoleProcessList(&mut pid, 1) == 1 && FreeConsole() != 0 };
    let result = ui::open(path);
    if detached && let Err(e) = &result {
        let message: Vec<_> = format!("{e:#}").encode_utf16().chain([0]).collect();
        // SAFETY: both strings are null-terminated and live through the call.
        unsafe {
            MessageBoxW(
                null_mut(),
                message.as_ptr(),
                windows_sys::w!("ZBS Mouse"),
                MB_OK | MB_ICONERROR,
            );
        }
    }
    result
}

// MSLLHOOKSTRUCT has no device handle. Do not guess which Raw Input mouse
// fired a hook. Store one explicitly labeled desktop profile on Windows.
pub fn devices() -> Result<Vec<DeviceInfo>> {
    let mut count = 0u32;
    let size = size_of::<RAWINPUTDEVICELIST>() as u32;
    // SAFETY: first query the size, then supply the same number of entries.
    let mut buttons = 0;
    let mut horizontal = false;
    let mut mice = 0;
    unsafe {
        if GetRawInputDeviceList(null_mut(), &mut count, size) == u32::MAX {
            return Err(io::Error::last_os_error().into());
        }
        let mut list = vec![RAWINPUTDEVICELIST::default(); count as usize];
        let n = GetRawInputDeviceList(list.as_mut_ptr(), &mut count, size);
        if n == u32::MAX {
            return Err(io::Error::last_os_error().into());
        }
        for item in list
            .iter()
            .take(n as usize)
            .filter(|r| r.dwType == RIM_TYPEMOUSE)
        {
            mice += 1;
            let mut bytes = size_of::<RID_DEVICE_INFO>() as u32;
            let mut info = RID_DEVICE_INFO {
                cbSize: bytes,
                ..Default::default()
            };
            if GetRawInputDeviceInfoW(
                item.hDevice,
                RIDI_DEVICEINFO,
                (&raw mut info).cast(),
                &mut bytes,
            ) != u32::MAX
                && info.dwType == RIM_TYPEMOUSE
            {
                buttons = buttons.max(info.Anonymous.mouse.dwNumberOfButtons);
                horizontal |= info.Anonymous.mouse.fHasHorizontalWheel != 0;
            }
        }
    }
    if mice == 0 {
        return Ok(vec![]);
    }
    let controls = controls(buttons, horizontal);
    Ok(vec![DeviceInfo {
        path: "all".into(),
        id: "0000:0000".into(),
        name: "All Windows mice".into(),
        controls,
    }])
}

fn controls(buttons: u32, horizontal: bool) -> Vec<Control> {
    // A zero count occurs when the driver's capabilities are unknown.
    let count = if buttons == 0 {
        3
    } else {
        buttons.min(5) as u8
    };
    let mut controls = (3..=count).filter_map(Control::button).collect::<Vec<_>>();
    if horizontal {
        controls.extend([Control::TiltLeft, Control::TiltRight]);
    }
    controls
}

fn foreground(need_name: bool) -> Option<(HWND, String)> {
    // SAFETY: use the active process's read-only query handle only for the
    // duration of QueryFullProcessImageNameW. Close it on every path.
    unsafe {
        let window = GetForegroundWindow();
        if window.is_null() {
            return None;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(window, &mut pid);
        if pid == 0 || pid == std::process::id() {
            return None;
        }
        if !need_name {
            return Some((window, String::new()));
        }
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return None;
        }
        let mut path = [0u16; 1024];
        let mut len = path.len() as u32;
        let ok = QueryFullProcessImageNameW(process, 0, path.as_mut_ptr(), &mut len);
        CloseHandle(process);
        if ok == 0 {
            return None;
        }
        let path = String::from_utf16_lossy(&path[..len as usize]);
        Some((window, path.rsplit('\\').next()?.to_owned()))
    }
}

fn decode(msg: u32, data: u32, reverse: bool) -> Option<(Control, Phase)> {
    let high = (data >> 16) as u16;
    let control = match msg {
        WM_MBUTTONDOWN | WM_MBUTTONUP => Control::Middle,
        WM_XBUTTONDOWN | WM_XBUTTONUP => match high {
            XBUTTON1 => Control::Back,
            XBUTTON2 => Control::Forward,
            _ => return None,
        },
        WM_MOUSEHWHEEL if high != 0 => {
            return Some((Control::tilt(high as i16 > 0, reverse), Phase::Scroll));
        }
        _ => return None,
    };
    Some((
        control,
        if matches!(msg, WM_MBUTTONUP | WM_XBUTTONUP) {
            Phase::Up
        } else {
            Phase::Down
        },
    ))
}

struct Handler {
    session: Option<Session>,
    router: Router,
    clock: Instant,
}

impl Handler {
    fn handle(&mut self, msg: u32, data: u32) -> bool {
        if msg == WM_MOUSEWHEEL && self.session.is_none() {
            println!("vertical {}", (data >> 16) as i16);
            return false;
        }
        let reverse = self.session.as_ref().is_some_and(|s| s.mouse.reverse_tilt);
        let Some((control, phase)) = decode(msg, data, reverse) else {
            return false;
        };
        let Some(s) = self.session.as_ref() else {
            println!("{control} {phase:?}");
            return false;
        };
        if phase == Phase::Up {
            return self
                .router
                .route(control, phase, None, None, self.clock.elapsed(), |_| false)
                != Decision::Pass;
        }
        let Ok(layer) = keys::layer() else {
            return false;
        };
        let Some((window, app)) = foreground(s.profile.is_none() && s.mouse.profiles.len() > 1)
        else {
            return false;
        };
        let selected = s
            .profile
            .as_deref()
            .unwrap_or_else(|| profile_name(&s.mouse, &app, true).unwrap_or(COMMON));
        let binding = s.mouse.binding(selected, control, layer);
        if unsafe { GetForegroundWindow() } != window {
            return false;
        }
        self.router.route(
            control,
            phase,
            layer,
            binding.as_ref(),
            self.clock.elapsed(),
            |shortcut| keys::send(shortcut, layer),
        ) != Decision::Pass
    }
}

// Low-level hooks are called on the installing thread, which owns this state.
thread_local! {
    static HANDLER:RefCell<Option<Handler>>=const{RefCell::new(None)};
}

unsafe extern "system" fn on_mouse(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32
        && l != 0
        && matches!(
            w as u32,
            WM_MBUTTONDOWN
                | WM_MBUTTONUP
                | WM_XBUTTONDOWN
                | WM_XBUTTONUP
                | WM_MOUSEHWHEEL
                | WM_MOUSEWHEEL
        )
    {
        // SAFETY: WH_MOUSE_LL supplies this structure during an HC_ACTION callback.
        let event = unsafe { &*(l as *const MSLLHOOKSTRUCT) };
        if event.flags & LLMHF_INJECTED == 0
            && std::panic::catch_unwind(|| {
                HANDLER.with(|slot| {
                    slot.try_borrow_mut().is_ok_and(|mut state| {
                        state
                            .as_mut()
                            .is_some_and(|h| h.handle(w as u32, event.mouseData))
                    })
                })
            })
            .unwrap_or(false)
        {
            return 1;
        }
    }
    // SAFETY: all parameters are the original callback arguments.
    unsafe { CallNextHookEx(null_mut(), code, w, l) }
}

struct Hook {
    hook: HHOOK,
    timer: usize,
}
impl Drop for Hook {
    fn drop(&mut self) {
        // SAFETY: both handles were created by pump on the current thread.
        unsafe {
            UnhookWindowsHookEx(self.hook);
            KillTimer(null_mut(), self.timer);
        }
        HANDLER.with(|s| s.take());
    }
}

fn pump(session: Option<Session>, stop: Arc<AtomicBool>, ready: impl FnOnce()) -> Result<()> {
    // SAFETY: on_mouse lives in this executable. The message pump and
    // thread-local callback state have the same lifetime as the guard.
    let _guard = unsafe {
        let timer = SetTimer(null_mut(), 0, 100, None);
        if timer == 0 {
            return Err(io::Error::last_os_error().into());
        }
        let hook = SetWindowsHookExW(WH_MOUSE_LL, Some(on_mouse), GetModuleHandleW(null()), 0);
        if hook.is_null() {
            let err = io::Error::last_os_error();
            KillTimer(null_mut(), timer);
            return Err(err.into());
        }
        Hook { hook, timer }
    };
    HANDLER.with(|s| {
        s.replace(Some(Handler {
            session,
            router: Router::default(),
            clock: Instant::now(),
        }))
    });
    ready();
    let mut msg = MSG::default();
    while !stop.load(Ordering::Relaxed) {
        // SAFETY: the queue and the timer belong to this thread.
        match unsafe { GetMessageW(&mut msg, null_mut(), 0, 0) } {
            -1 => return Err(io::Error::last_os_error().into()),
            0 => break,
            _ => unsafe {
                DispatchMessageW(&msg);
            },
        }
    }
    Ok(())
}

struct Instance(HANDLE);

impl Instance {
    fn acquire() -> Result<Self> {
        // One mapping hook per interactive Windows session. A second hook
        // would apply another profile to events the first chose to pass.
        let handle = unsafe { CreateMutexW(null(), 0, windows_sys::w!("Local\\ZBSMouseMapping")) };
        if handle.is_null() {
            return Err(io::Error::last_os_error().into());
        }
        let guard = Self(handle);
        ensure!(
            unsafe { GetLastError() } != ERROR_ALREADY_EXISTS,
            "ZBS Mouse is already remapping input. Stop the other instance first."
        );
        Ok(guard)
    }
}
impl Drop for Instance {
    fn drop(&mut self) {
        // SAFETY: acquire retained one open handle without owning the mutex.
        unsafe {
            CloseHandle(self.0);
        }
    }
}

pub fn run(session: Session, ready: impl FnOnce()) -> Result<()> {
    ensure!(
        session.device.path == "all",
        "Windows only supports the shared mouse profile"
    );
    let _instance = Instance::acquire()?;
    let stop = session.stop.clone();
    pump(Some(session), stop, ready)
}

pub fn probe(info: DeviceInfo, stop: Arc<AtomicBool>) -> Result<()> {
    println!("{} (read only)", info.name);
    pump(None, stop, || {})
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn respect_reported_button_counts_and_the_hook_limit() {
        assert!(controls(2, false).is_empty());
        assert_eq!(controls(0, false), vec![Control::Middle]);
        assert_eq!(
            controls(12, true),
            vec![
                Control::Middle,
                Control::Back,
                Control::Forward,
                Control::TiltLeft,
                Control::TiltRight,
            ]
        );
    }
    #[test]
    fn only_supported_messages_route() {
        assert_eq!(
            decode(WM_XBUTTONDOWN, 1 << 16, false),
            Some((Control::Back, Phase::Down))
        );
        assert_eq!(
            decode(WM_XBUTTONUP, 2 << 16, false),
            Some((Control::Forward, Phase::Up))
        );
        assert_eq!(
            decode(WM_MBUTTONUP, 0, false),
            Some((Control::Middle, Phase::Up))
        );
        assert_eq!(
            decode(WM_MOUSEHWHEEL, 0xff88_0000, false),
            Some((Control::TiltLeft, Phase::Scroll))
        );
        assert_eq!(
            decode(WM_MOUSEHWHEEL, 120 << 16, true),
            Some((Control::TiltLeft, Phase::Scroll))
        );
        for msg in [WM_MOUSEMOVE, WM_LBUTTONDOWN, WM_RBUTTONUP, WM_MOUSEWHEEL] {
            assert_eq!(decode(msg, 120 << 16, false), None);
        }
    }
}
