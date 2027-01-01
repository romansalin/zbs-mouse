//! Only one application is ever targeted. Core Foundation calls the tap on
//! the main run loop, shared with AppKit (GUI) or pumped by the CLI.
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
    CGEvent, CGEventTapOptions, CGEventTapPlacement, CGEventTapProxy, CGEventType,
};
use std::{
    cell::RefCell,
    collections::HashMap,
    ffi::c_void,
    ptr::NonNull,
    rc::{Rc, Weak},
    time::Duration,
};
use zbs_core::{Configuration, Control, Decision, Mouse, Phase, Router, Shortcut};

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
}

struct Rules {
    reverse: bool,
    slots: HashMap<String, Decision>,
}

impl Rules {
    fn for_app(mouse: &Mouse, reported: &[Control], profile: &str, bundle: &str) -> Option<Self> {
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
}

pub fn has_rules(mouse: &Mouse, controls: &[Control], fixed: Option<&str>) -> bool {
    mouse.profiles.keys().any(|app| {
        fixed.is_none_or(|p| p == app) && Rules::for_app(mouse, controls, app, app).is_some()
    })
}

struct Stream {
    target: Target,
    route: Route,
    senders: HashMap<u64, String>,
    rules: HashMap<String, Rules>,
    routers: HashMap<u64, Router>,
    probe: Option<String>,
    disabled: bool,
}

impl Stream {
    fn handle(&mut self, proxy: CGEventTapProxy, event: &CGEvent) -> Option<bool> {
        let sender = input::sender(event)?;
        let id = self.senders.get(&sender)?;
        if let Some(probe) = &self.probe {
            if id == probe
                && let Some(input) = Input::decode(event, false)
                && matches!(input.phase, Phase::Down | Phase::Scroll)
                && foreground().as_ref() == Some(&self.target)
            {
                println!("{}  {}", id, input.control);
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
        let result = self.routers.entry(sender).or_default().route_resolved(
            input.control,
            input.phase,
            input.layer,
            decision,
            Duration::from_nanos(CGEvent::timestamp(Some(event))),
            |shortcut| deliver(self.route, self.target.pid, proxy, shortcut),
        );
        Some(result != Decision::Pass)
    }
}

fn deliver(route: Route, pid: i32, proxy: CGEventTapProxy, shortcut: &Shortcut) -> bool {
    let Some(code) = keys::code(&shortcut.key) else {
        return false;
    };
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
            Route::PostToPid => CGEvent::post_to_pid(pid, Some(key)),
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

pub struct Engine {
    _main: MainThreadMarker,
    tap: Option<Tap>,
}

impl Engine {
    pub fn new(main: MainThreadMarker) -> Self {
        Self {
            _main: main,
            tap: None,
        }
    }
    pub fn stop(&mut self) {
        self.tap = None;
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
        probe: Option<&str>,
    ) -> State {
        if self.take_pause() {
            return State::Paused;
        }
        let Some(target) = foreground() else {
            self.stop();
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
            self.stop();
            return State::Idle;
        }
        let route = match access::route(app) {
            Ok(route) => route,
            Err(issue) => {
                self.stop();
                return State::Blocked(app.clone(), issue);
            }
        };
        if let Some(tap) = &self.tap
            && tap.port.is_valid()
            && CGEvent::tap_is_enabled(&tap.port)
        {
            let mut stream = tap.stream.borrow_mut();
            if stream.target == target && stream.route == route && stream.probe.as_deref() == probe
            {
                let old = std::mem::replace(&mut stream.senders, hardware.senders.clone());
                stream
                    .routers
                    .retain(|id, _| old.get(id) == hardware.senders.get(id));
                stream.rules = rules;
                return State::Running(app.clone());
            }
        }
        self.stop();
        self.tap = Tap::start(Stream {
            target: target.clone(),
            route,
            senders: hardware.senders.clone(),
            rules,
            routers: HashMap::new(),
            probe: probe.map(String::from),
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
        mouse.enabled = false;
        assert!(!has_rules(&mouse, &[], None));
    }
}
