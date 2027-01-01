//! Observe auxiliary clicks and scrolling only in the foreground process.
//! The tap runs on the main run loop, shared with AppKit (GUI) or pumped by the CLI.
use super::{
    access::{self, Issue, Route},
    hardware::Hardware,
    input::{self, Input},
    keys,
};
use objc2::MainThreadMarker;
use objc2_app_kit::NSWorkspace;
use objc2_core_foundation::{
    CFMachPort, CFRetained, CFRunLoop, CFRunLoopSource, kCFRunLoopCommonModes,
};
use objc2_core_graphics::{
    CGEvent, CGEventTapLocation, CGEventTapOptions, CGEventTapPlacement, CGEventTapProxy,
    CGEventType,
};
use std::{
    cell::RefCell,
    collections::HashMap,
    ffi::{OsStr, c_void},
    fs::File,
    os::unix::{ffi::OsStrExt, fs::OpenOptionsExt},
    path::{Path, PathBuf},
    ptr::NonNull,
    rc::{Rc, Weak},
    time::Duration,
};
use zbs_core::{Configuration, Control, Decision, Modifier, Mouse, Phase, Router, Shortcut};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    pub pid: i32,
    pub bundle: String,
}

pub fn foreground() -> Option<Target> {
    let app = NSWorkspace::sharedWorkspace().frontmostApplication()?;
    let pid = app.processIdentifier();
    if pid <= 0 || pid == std::process::id() as i32 {
        return None;
    }
    Some(Target {
        pid,
        bundle: app.bundleIdentifier()?.to_string(),
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    Idle,
    Running(String),
    Blocked(String, Issue),
    Paused,
    Unavailable(String),
}

fn needs_system_post(decision: &Decision) -> bool {
    matches!(decision, Decision::Send(shortcut) if keys::switches_spaces(shortcut))
}

fn permitted(decision: Decision, route: Option<Route>) -> Decision {
    match route {
        None => Decision::Pass,
        Some(Route::ProcessTap) if needs_system_post(&decision) => Decision::Pass,
        Some(_) => decision,
    }
}

pub(crate) struct Rules {
    reverse: bool,
    slots: HashMap<String, Decision>,
}

impl Rules {
    pub(crate) fn for_app(
        mouse: &Mouse,
        reported: &[Control],
        profile: &str,
        bundle: &str,
    ) -> Option<Self> {
        if !mouse.enabled {
            return None;
        }
        let available = mouse.available(reported);
        let slots: HashMap<_, _> = mouse
            .resolved_profile(profile)
            .into_iter()
            .filter_map(|(slot, b)| {
                let key = slot.rsplit('+').next()?.parse::<Control>().ok()?;
                let decision = keys::resolve(&b, bundle);
                (available.contains(&key) && decision != Decision::Pass).then_some((slot, decision))
            })
            .collect();
        (!slots.is_empty()).then_some(Self {
            reverse: mouse.reverse_tilt,
            slots,
        })
    }

    #[cfg(any(feature = "ui", test))]
    pub(crate) fn switches_spaces(&self) -> bool {
        self.slots.values().any(needs_system_post)
    }

    pub(crate) fn has_app_actions(&self) -> bool {
        self.slots.values().any(|d| !needs_system_post(d))
    }
}

pub fn has_rules(mouse: &Mouse, controls: &[Control], fixed: Option<&str>) -> bool {
    mouse.profiles.keys().any(|app| {
        fixed.is_none_or(|p| p == app) && Rules::for_app(mouse, controls, app, app).is_some()
    })
}

#[derive(Clone)]
pub struct Probe {
    pub id: String,
    pub events: std::sync::mpsc::SyncSender<Control>,
}

struct Stream {
    target: Target,
    senders: HashMap<u64, String>,
    rules: HashMap<String, Rules>,
    routers: HashMap<u64, Router>,
    probe: Option<Probe>,
    disabled: bool,
}

impl Stream {
    fn handle(&mut self, proxy: CGEventTapProxy, event: &CGEvent) -> Option<bool> {
        let sender = input::sender(event)?;
        let id = self.senders.get(&sender)?;
        if let Some(probe) = &self.probe {
            if id == &probe.id
                && let Some(input) = Input::decode(event, false)
                && matches!(input.phase, Phase::Down | Phase::Scroll)
                && foreground().as_ref() == Some(&self.target)
            {
                let _ = probe.events.try_send(input.control);
            }
            return None;
        }
        let rules = self.rules.get(id)?;
        let input = Input::decode(event, rules.reverse)?;
        let slot = input.control.slot(input.layer);
        let decision = rules.slots.get(&slot).cloned().unwrap_or(Decision::Pass);
        if foreground().as_ref() != Some(&self.target) {
            return None;
        }
        // Recheck the active app before consuming a mapped press, including
        // repeats. The router pairs drags and releases with the original down.
        let route =
            if matches!(input.phase, Phase::Down | Phase::Scroll) && decision != Decision::Pass {
                access::route(&self.target.bundle).ok()
            } else {
                None
            };
        let result = self.routers.entry(sender).or_default().route_resolved(
            input.control,
            input.phase,
            input.layer,
            permitted(decision, route),
            Duration::from_nanos(CGEvent::timestamp(Some(event))),
            |shortcut| {
                route.is_some_and(|r| deliver(r, self.target.pid, proxy, shortcut, input.layer))
            },
        );
        Some(result != Decision::Pass)
    }
}

fn deliver(
    route: Route,
    pid: i32,
    proxy: CGEventTapProxy,
    shortcut: &Shortcut,
    held: Option<Modifier>,
) -> bool {
    let Some(code) = keys::code(&shortcut.key) else {
        return false;
    };
    // Mission Control handles these before events reach the focused application.
    // A per-app grant never authorizes posting to the system event stream.
    if keys::switches_spaces(shortcut) {
        if route != Route::PostEvents {
            return false;
        }
        let Some(events) = keys::space_events(code, held) else {
            return false;
        };
        for event in events {
            CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&event));
        }
        return true;
    }
    let (Some(down), Some(up)) = (
        CGEvent::new_keyboard_event(None, code, true),
        CGEvent::new_keyboard_event(None, code, false),
    ) else {
        return false;
    };
    let flags = shortcut
        .modifiers
        .iter()
        .copied()
        .map(input::flag)
        .collect();
    for key in [&down, &up] {
        CGEvent::set_flags(Some(key), flags);
        match route {
            Route::PostEvents => CGEvent::post_to_pid(pid, Some(key)),
            Route::ProcessTap if proxy.is_null() => return false,
            // SAFETY: called synchronously with the active PID tap's proxy.
            Route::ProcessTap => unsafe { CGEvent::tap_post_event(proxy, Some(key)) },
        }
    }
    true
}

// One tap per main thread. Compare the opaque context by identity only. A late
// callback after a tap was replaced can never dereference the former stream.
thread_local! { static ACTIVE: RefCell<Weak<RefCell<Stream>>> = const {RefCell::new(Weak::new())}; }

unsafe extern "C-unwind" fn callback(
    proxy: CGEventTapProxy,
    kind: CGEventType,
    event: NonNull<CGEvent>,
    context: *mut c_void,
) -> *mut CGEvent {
    let consumed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let stream = ACTIVE.with(|slot| slot.borrow().upgrade())?;
        if Rc::as_ptr(&stream).cast_mut().cast::<c_void>() != context {
            return None;
        }
        let mut stream = stream.try_borrow_mut().ok()?;
        match kind {
            CGEventType::TapDisabledByUserInput => {
                stream.disabled = true;
                None
            }
            CGEventType::TapDisabledByTimeout => None,
            _ if stream.disabled => None,
            // SAFETY: Core Graphics keeps the event alive for this callback.
            _ => stream.handle(proxy, unsafe { event.as_ref() }),
        }
    }))
    .ok()
    .flatten()
    .unwrap_or_default();
    if consumed {
        std::ptr::null_mut()
    } else {
        event.as_ptr()
    }
}

pub fn port(pid: i32, passive: bool, context: *mut c_void) -> Option<CFRetained<CFMachPort>> {
    if pid <= 0 {
        return None;
    }
    let options = if passive {
        CGEventTapOptions::ListenOnly
    } else {
        CGEventTapOptions::Default
    };
    // SAFETY: the callback has the Quartz ABI and treats context as an opaque token.
    unsafe {
        CGEvent::tap_create_for_pid(
            pid,
            CGEventTapPlacement::HeadInsertEventTap,
            options,
            input::MASK,
            Some(callback),
            context,
        )
    }
}

struct Tap {
    port: CFRetained<CFMachPort>,
    source: CFRetained<CFRunLoopSource>,
    stream: Rc<RefCell<Stream>>,
}

impl Drop for Tap {
    fn drop(&mut self) {
        self.source.invalidate();
        self.port.invalidate();
    }
}

impl Tap {
    fn start(stream: Stream) -> Option<Self> {
        let run_loop = CFRunLoop::main()?;
        let stream = Rc::new(RefCell::new(stream));
        let token = Rc::as_ptr(&stream).cast_mut().cast::<c_void>();
        let port = port(
            stream.borrow().target.pid,
            stream.borrow().probe.is_some(),
            token,
        )?;
        let Some(source) = CFMachPort::new_run_loop_source(None, Some(&port), 0) else {
            port.invalidate();
            return None;
        };
        let tap = Self {
            port,
            source,
            stream,
        };
        ACTIVE.with(|slot| *slot.borrow_mut() = Rc::downgrade(&tap.stream));
        // SAFETY: this is a constant defined by CoreFoundation.
        run_loop.add_source(Some(&tap.source), unsafe { kCFRunLoopCommonModes });
        CGEvent::tap_enable(&tap.port, true);
        CGEvent::tap_is_enabled(&tap.port).then_some(tap)
    }
}

// Finder and a terminal can have different TMPDIR values for the same user.
fn lock_path() -> anyhow::Result<PathBuf> {
    let mut buf = [0u8; libc::PATH_MAX as usize];
    // SAFETY: confstr writes at most buf.len() bytes and counts the final NUL.
    let len = unsafe {
        libc::confstr(
            libc::_CS_DARWIN_USER_TEMP_DIR,
            buf.as_mut_ptr().cast(),
            buf.len(),
        )
    };
    anyhow::ensure!(
        len > 1 && len <= buf.len(),
        "Cannot find the macOS user temporary directory"
    );
    let dir = Path::new(OsStr::from_bytes(&buf[..len - 1]));
    Ok(dir.join("dev.romansalin.zbs-mouse.mapping.lock"))
}

// A passthrough in one process must not become a shortcut in another.
// Keep the file in place. Closing the descriptor releases the advisory lock,
// including when a process exits unexpectedly.
fn mapping_lock(path: &Path) -> anyhow::Result<File> {
    let file = File::options()
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW)
        .open(path)?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(std::fs::TryLockError::WouldBlock) => {
            anyhow::bail!("ZBS Mouse is already remapping input. Stop the other instance first.")
        }
        Err(std::fs::TryLockError::Error(error)) => Err(error.into()),
    }
}

pub struct Engine {
    _main: MainThreadMarker,
    tap: Option<Tap>,
    session: Option<File>,
}

impl Engine {
    pub fn new(main: MainThreadMarker) -> Self {
        Self {
            _main: main,
            tap: None,
            session: None,
        }
    }
    pub fn stop(&mut self) {
        self.tap = None;
        self.session = None;
    }

    pub fn take_pause(&mut self) -> bool {
        let paused = self
            .tap
            .as_ref()
            .is_some_and(|tap| tap.stream.borrow().disabled);
        if paused {
            self.stop();
        }
        paused
    }

    pub fn refresh(
        &mut self,
        config: &Configuration,
        hardware: &Hardware,
        fixed: Option<&str>,
        probe: Option<&Probe>,
    ) -> State {
        if self.take_pause() {
            return State::Paused;
        }
        if probe.is_none() {
            if !hardware.devices.iter().any(|(id, device)| {
                config
                    .mice
                    .get(id)
                    .is_some_and(|mouse| has_rules(mouse, &device.controls, fixed))
            }) {
                self.stop();
                return State::Idle;
            }
            if self.session.is_none() {
                match lock_path().and_then(|path| mapping_lock(&path)) {
                    Ok(file) => self.session = Some(file),
                    Err(error) => return State::Unavailable(error.to_string()),
                }
            }
        }
        // Focus changes replace the tap, while the same session owns the rules.
        let Some(target) = foreground() else {
            self.tap = None;
            return State::Idle;
        };
        let mut rules = HashMap::new();
        let app = &target.bundle;
        for (id, device) in &hardware.devices {
            if let Some(mouse) = config.mice.get(id)
                && let Some(active) =
                    Rules::for_app(mouse, &device.controls, fixed.unwrap_or(app), app)
            {
                rules.insert(id.clone(), active);
            }
        }
        if rules.is_empty() && probe.is_none() {
            self.tap = None;
            return State::Idle;
        }
        let route = match access::route(app) {
            Ok(route) => route,
            Err(issue) => {
                self.tap = None;
                return State::Blocked(app.clone(), issue);
            }
        };
        if route == Route::ProcessTap
            && probe.is_none()
            && !rules.values().any(Rules::has_app_actions)
        {
            self.tap = None;
            return State::Blocked(app.clone(), Issue::Shortcuts);
        }
        if let Some(tap) = &self.tap
            && tap.port.is_valid()
            && CGEvent::tap_is_enabled(&tap.port)
        {
            let mut stream = tap.stream.borrow_mut();
            if stream.target == target
                && stream.probe.as_ref().map(|p| &p.id) == probe.map(|p| &p.id)
            {
                let old = std::mem::replace(&mut stream.senders, hardware.senders.clone());
                stream
                    .routers
                    .retain(|id, _| old.get(id) == hardware.senders.get(id));
                stream.rules = rules;
                return State::Running(app.clone());
            }
        }
        self.tap = None;
        self.tap = Tap::start(Stream {
            target: target.clone(),
            senders: hardware.senders.clone(),
            rules,
            routers: HashMap::new(),
            probe: probe.cloned(),
            disabled: false,
        });
        if self.tap.is_some() {
            State::Running(app.clone())
        } else {
            State::Blocked(app.clone(), Issue::Tap)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zbs_core::{Action, Binding, COMMON, Modifier};

    #[test]
    fn app_overrides_win_before_selecting_the_system_shortcut_route() {
        let mut mouse = Mouse::new("Test");
        let controls = [Control::Back, Control::Forward];
        for (slot, key) in [("back", "←"), ("forward", "→")] {
            let shortcut = Shortcut::new(key, &[Modifier::Control]);
            mouse
                .profiles
                .get_mut(COMMON)
                .unwrap()
                .insert(slot.into(), Binding::custom(shortcut));
        }
        for (app, back, forward) in [
            ("com.apple.Safari", Action::Back, Action::Forward),
            (keys::CHROME, Action::Back, Action::Forward),
            (keys::ITERM, Action::SplitVertical, Action::SplitHorizontal),
        ] {
            let profile = mouse.profiles.entry(app.into()).or_default();
            profile.insert("back".into(), Binding::new(back));
            profile.insert("forward".into(), Binding::new(forward));
            let rules = Rules::for_app(&mouse, &controls, app, app).unwrap();
            assert!(!rules.switches_spaces());
            assert!(rules.has_app_actions());
            assert_eq!(rules.slots["back"], keys::resolve(&Binding::new(back), app));
            assert_eq!(
                rules.slots["forward"],
                keys::resolve(&Binding::new(forward), app)
            );
        }
        for app in [COMMON, "com.apple.finder"] {
            let rules = Rules::for_app(&mouse, &controls, app, app).unwrap();
            assert!(rules.switches_spaces());
            assert!(!rules.has_app_actions());
        }
        mouse.profiles.get_mut(keys::CHROME).unwrap().remove("back");
        let mixed = Rules::for_app(&mouse, &controls, keys::CHROME, keys::CHROME).unwrap();
        assert!(mixed.switches_spaces());
        assert!(mixed.has_app_actions());
        let app = Some(Route::ProcessTap);
        let system = Some(Route::PostEvents);
        let desktop = mixed.slots["back"].clone();
        let forward = mixed.slots["forward"].clone();
        assert_eq!(permitted(desktop.clone(), system), desktop);
        assert_eq!(permitted(desktop, app), Decision::Pass);
        assert_eq!(permitted(forward.clone(), app), forward);
        assert_eq!(permitted(forward, None), Decision::Pass);
        assert_eq!(permitted(Decision::Consume, None), Decision::Pass);
    }

    #[test]
    fn a_second_mapper_must_wait_until_stop() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("session.lock");
        let active = mapping_lock(&path).unwrap();
        let error = mapping_lock(&path).unwrap_err();
        assert!(error.to_string().contains("already remapping"));
        drop(active);
        assert!(mapping_lock(&path).is_ok());
    }

    #[test]
    fn rules_include_learned_buttons_and_honor_explicit_passthrough() {
        let mut mouse = Mouse::new("Test");
        mouse
            .profiles
            .get_mut(COMMON)
            .unwrap()
            .insert("shift+button9".into(), Binding::new(Action::Hide));
        assert!(!has_rules(&mouse, &[], None));
        mouse.learn(Control::Extra(9));
        let rules = Rules::for_app(&mouse, &[], "app", "app").unwrap();
        assert_eq!(
            rules.slots["shift+button9"],
            Decision::Send(Shortcut::new("H", &[Modifier::Command]))
        );
        mouse
            .profiles
            .entry("app".into())
            .or_default()
            .insert("shift+button9".into(), Binding::new(Action::Passthrough));
        assert!(Rules::for_app(&mouse, &[], "app", "app").is_none());
        assert!(!has_rules(&mouse, &[], Some("app")));
        assert!(has_rules(&mouse, &[], None));
        mouse.enabled = false;
        assert!(!has_rules(&mouse, &[], None));
    }
}
