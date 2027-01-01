use super::*;
use crate::platform::{
    access, applications,
    engine::{self, State},
    hardware::{self, Hardware},
    input::Input,
    menu::{self, Command, Menu},
    monitor::Monitor,
    preferences, sparkle,
};
use objc2::MainThreadMarker;
use objc2_app_kit::NSWorkspace;
use objc2_foundation::{NSArray, NSBundle, NSString, NSURL};
use objc2_service_management::SMAppServiceStatus as Login;
use std::collections::HashSet;
use std::sync::mpsc;

pub(super) struct Runtime {
    pub main: MainThreadMarker,
    pub(super) hardware: Hardware,
    engine: engine::Engine,
    menu: Option<Menu>,
    monitor: Option<Monitor>,
    input: Option<mpsc::Receiver<(u64, Input)>>,
    updates: Option<sparkle::Updates>,
    checked: Instant,
    scan_at: Option<Instant>,
    clear_at: Option<Instant>,
    failed: HashSet<String>,
    requested: Option<String>,
}

impl Runtime {
    pub(super) fn new() -> Result<Self> {
        let main = MainThreadMarker::new().context("Open settings on the main thread")?;
        Ok(Self {
            main,
            hardware: Hardware::default(),
            engine: engine::Engine::new(main),
            menu: None,
            monitor: None,
            input: None,
            updates: None,
            checked: Instant::now(),
            scan_at: None,
            clear_at: None,
            failed: HashSet::new(),
            requested: None,
        })
    }
}

impl Editor {
    pub(super) fn language(&self) -> String {
        preferences::language()
    }

    pub(super) fn persist_language(&self, name: &str) -> Result<()> {
        preferences::set_language(name);
        Ok(())
    }

    pub(super) fn start(&mut self, ui: &Settings) -> Result<()> {
        let v = &ui.global::<View>();
        let weak = ui.as_weak();
        let main = self.runtime.main;
        let (tx, input) = mpsc::channel();
        self.runtime.input = Some(input);
        self.runtime.monitor = Some(Monitor::new(main, move |sender, event| {
            if let Some(ui) = weak.upgrade() {
                let view = ui.global::<View>();
                if view.get_editable() && !view.get_settings() {
                    let _ = tx.send((sender, event));
                }
            }
        }));
        self.runtime.menu = Some(Menu::new(main));
        let has_config = self.path.try_exists()?;
        if !has_config {
            self.save(v).inspect_err(|_| self.block(v))?;
            status(v, "");
        }
        if self.path == platform::config_path()? {
            if let Err(err) = preferences::initialize_login(has_config) {
                show_error(v, err);
            }
            if sparkle::supported() {
                v.set_updates(true);
                match sparkle::Updates::start(main) {
                    Ok(updater) => self.runtime.updates = Some(updater),
                    Err(err) => show_error(v, err),
                }
            }
        }
        self.update_preferences(v);
        self.refresh(v)
    }

    // Never resume stale mappings on an unrelated focus or device change.
    pub(super) fn block(&mut self, v: &View) {
        self.runtime.engine.stop();
        v.set_blocked(true);
        v.set_permission("".into());
        v.set_sheet(Sheet::None);
        self.edit = None;
    }

    pub(super) fn refresh(&mut self, v: &View) -> Result<()> {
        if v.get_blocked() {
            return Ok(());
        }
        let hardware = match hardware::scan() {
            Ok(hardware) => hardware,
            Err(error) => {
                // Old sender IDs cannot be trusted while discovery is unavailable.
                self.runtime.engine.stop();
                self.runtime.hardware = Hardware::default();
                self.runtime.scan_at = Some(Instant::now() + Duration::from_secs(5));
                self.set_devices(v, vec![]);
                v.set_device_hint(
                    labels::text(v.get_locale(), "Could not detect mice. Retrying…").into(),
                );
                eprintln!("{error:#}");
                return Ok(());
            }
        };
        let mut next = self.config.clone();
        for d in hardware.devices.values() {
            next.mice
                .entry(d.id.clone())
                .or_insert_with(|| applications::discover(&d.name, &d.controls));
        }
        if next != self.config {
            self.file.save(&next).inspect_err(|_| self.block(v))?;
            self.config = next;
        }
        let mut devices: Vec<_> = hardware.devices.values().cloned().collect();
        for (id, mouse) in &self.config.mice {
            if !hardware.devices.contains_key(id) {
                devices.push(DeviceInfo {
                    path: id.clone(),
                    id: id.clone(),
                    name: mouse.name.clone(),
                    controls: vec![],
                });
            }
        }
        if self.device().is_some_and(|device| {
            self.runtime.hardware.devices.contains_key(&device.id)
                != hardware.devices.contains_key(&device.id)
        }) {
            // A device with no declared controls can look identical after disconnect.
            self.devices.clear();
        }
        self.runtime.hardware = hardware;
        self.set_devices(v, devices);
        self.sync(v);
        Ok(())
    }

    fn sync(&mut self, v: &View) {
        if v.get_paused() || v.get_blocked() {
            self.runtime.engine.stop();
            return;
        }
        match self
            .runtime
            .engine
            .refresh(&self.config, &self.runtime.hardware, None, None)
        {
            State::Unavailable(error) => {
                v.set_paused(true);
                self.update_preferences(v);
                show_error(v, anyhow::anyhow!(error));
            }
            State::Paused => {
                v.set_paused(true);
                status(v, "Mappings paused");
                self.update_preferences(v);
            }
            State::Blocked(id, access::Issue::Tap) => {
                self.runtime.failed.insert(id);
            }
            State::Running(id) | State::Blocked(id, _) => {
                self.runtime.failed.remove(&id);
            }
            State::Idle => {}
        }
    }

    pub(super) fn update_preferences(&self, v: &View) {
        let locale = v.get_locale();
        let visible = preferences::menu_visible();
        v.set_menu_visible(visible);
        v.set_installed(preferences::installed());
        let login = preferences::login_status();
        v.set_login(login == Login::Enabled);
        v.set_login_approval(login == Login::RequiresApproval);
        v.set_automatic(
            self.runtime
                .updates
                .as_ref()
                .is_some_and(sparkle::Updates::automatic),
        );
        v.set_version(sparkle::version(labels::text(locale, "Local build")).into());
        if let Some(menu) = &self.runtime.menu {
            menu.configure(visible, v.get_paused(), v.get_updates(), |key| {
                labels::text(locale, key).into()
            });
        }
    }

    pub(super) fn platform_details(&mut self, v: &View, device: &DeviceInfo, mouse: &Mouse) {
        let present = self.runtime.hardware.devices.contains_key(&device.id);
        v.set_disconnected(!present);
        let hint = if present {
            "Try a button here"
        } else {
            "Disconnected"
        };
        v.set_device_hint(labels::text(v.get_locale(), hint).into());
        v.set_requestable(false);
        v.set_permission("".into());
        let requested = self.runtime.requested.take();
        if !present || v.get_blocked() || v.get_paused() {
            return;
        }
        let Some(rules) =
            engine::Rules::for_app(mouse, &device.controls, &self.profile, &self.profile)
        else {
            return;
        };
        let needs_system = rules.switches_spaces() && !access::can_post();
        let text = if needs_system && (self.profile == COMMON || !rules.has_app_actions()) {
            ""
        } else if self.profile == COMMON {
            "Common mappings work only in apps you allow. Select a profile to check its access."
        } else {
            match access::route(&self.profile) {
                Err(access::Issue::Target) if access::scoped() => {
                    if requested.as_deref() == Some(&self.profile) {
                        self.runtime.requested = requested;
                        "If no dialog appears, open Privacy & Security → System & App Protection Override. Add this copy with +, then use Choose Apps to allow only the selected app."
                    } else {
                        v.set_requestable(true);
                        "Allow this copy of ZBS Mouse to control the selected app."
                    }
                }
                Err(access::Issue::Target) => {
                    "Check Accessibility permission for this copy of ZBS Mouse."
                }
                Err(access::Issue::Shortcuts) => {
                    "macOS has not granted permission to send shortcuts. Mouse input passes through."
                }
                Err(access::Issue::Tap) => unreachable!(),
                Ok(_) if self.runtime.failed.contains(&self.profile) => {
                    "Could not attach the mouse event handler. Switch to the selected app to retry."
                }
                Ok(_) => "",
            }
        };
        let text = labels::text(v.get_locale(), text);
        if needs_system {
            let notice = labels::text(
                v.get_locale(),
                "Switching desktops with ⌃← or ⌃→ requires permission to control the whole Mac. With access to selected apps only, these buttons keep their usual behavior.",
            );
            v.set_permission(format!("{text}\n{notice}").trim_start().into());
        } else {
            v.set_permission(text.into());
        }
    }

    fn detect(&mut self, v: &View, sender: u64, input: Input) -> Result<()> {
        let Some(id) = self.runtime.hardware.senders.get(&sender) else {
            return Ok(());
        };
        if !self.device().is_some_and(|d| &d.id == id)
            || v.get_settings()
            || v.get_modal()
            || v.get_blocked()
        {
            return Ok(());
        }
        let mut mouse = self.mouse();
        let control = match input.control {
            Control::TiltLeft if mouse.reverse_tilt => Control::TiltRight,
            Control::TiltRight if mouse.reverse_tilt => Control::TiltLeft,
            other => other,
        };
        if !self.controls.contains(&control) {
            mouse.learn(control);
            self.change(v, mouse)?;
        }
        if let Some(index) = self.controls.iter().position(|&c| c == control) {
            v.set_detected(index as i32);
            self.runtime.clear_at = Some(Instant::now() + Duration::from_millis(1200));
        }
        Ok(())
    }

    pub(super) fn rescale(&mut self, v: &View, scale: f32) {
        if self.scale != scale {
            self.scale = scale;
            self.apps.clear();
            v.set_icons(symbols(scale));
            self.render(v);
        }
    }

    pub(super) fn poll(&mut self, window: &Settings, v: &View) -> Result<()> {
        self.rescale(v, window.window().scale_factor());
        if self.runtime.engine.take_pause() {
            v.set_paused(true);
            status(v, "Mappings paused");
            self.update_preferences(v);
            self.render(v);
        }
        let now = Instant::now();
        if self.runtime.clear_at.is_some_and(|at| now >= at) {
            self.runtime.clear_at = None;
            v.set_detected(-1);
        }
        while let Some((sender, input)) = self
            .runtime
            .input
            .as_ref()
            .and_then(|rx| rx.try_recv().ok())
        {
            if window.window().is_visible() {
                self.detect(v, sender, input)?;
            }
        }
        while let Some(command) = self.runtime.menu.as_ref().and_then(Menu::next) {
            match command {
                Command::Profiles | Command::Settings | Command::About => {
                    if !v.get_modal() {
                        v.set_settings(command == Command::Settings);
                        if command == Command::About {
                            self.open_sheet(v, Sheet::About, -1, None)?;
                        }
                    }
                    window.window().set_minimized(false);
                    window.show()?;
                    menu::activate(self.runtime.main);
                }
                Command::Issue => {
                    webbrowser::open("https://github.com/romansalin/zbs-mouse/issues")?
                }
                Command::Pause => self.toggle(v)?,
                Command::Check => self.check(v)?,
                Command::Quit => slint::quit_event_loop()?,
            }
        }
        let periodic = self.runtime.checked.elapsed() >= Duration::from_secs(5);
        if periodic {
            self.runtime.checked = now;
        }
        let Some(monitor) = self.runtime.monitor.as_ref() else {
            return Ok(());
        };
        let focus = monitor.focus_changed();
        if monitor.needs_scan(periodic) {
            self.runtime.scan_at = Some(now + Duration::from_millis(300));
        }
        if self.runtime.scan_at.is_some_and(|at| now >= at) {
            self.runtime.scan_at = None;
            self.refresh(v)?;
        } else if periodic || focus {
            self.sync(v);
            if window.window().is_visible() {
                if let Some(d) = self.device().cloned() {
                    self.platform_details(v, &d, &self.mouse());
                }
                if v.get_settings() {
                    self.update_preferences(v);
                }
            }
        }
        Ok(())
    }

    pub(super) fn toggle(&mut self, v: &View) -> Result<()> {
        v.set_paused(!v.get_paused());
        status(
            v,
            if v.get_paused() {
                "Mappings paused"
            } else {
                ""
            },
        );
        self.update_preferences(v);
        self.render(v);
        self.sync(v);
        Ok(())
    }

    pub(super) fn shutdown(&mut self) {
        self.runtime.engine.stop();
    }

    pub(super) fn show_file(&self) -> Result<()> {
        let url = NSURL::fileURLWithPath(&NSString::from_str(&self.path.to_string_lossy()));
        NSWorkspace::sharedWorkspace()
            .activateFileViewerSelectingURLs(&NSArray::from_slice(&[url.as_ref()]));
        Ok(())
    }

    pub(super) fn automatic(&self, v: &View) -> Result<()> {
        let updater = self.runtime.updates.as_ref().context("Update failed")?;
        updater.set_automatic(!updater.automatic());
        v.set_automatic(updater.automatic());
        Ok(())
    }

    pub(super) fn check(&mut self, v: &View) -> Result<()> {
        if v.get_updates() {
            menu::activate(self.runtime.main);
            if self.runtime.updates.is_none() {
                self.runtime.updates = Some(sparkle::Updates::start(self.runtime.main)?);
            }
            self.runtime.updates.as_ref().unwrap().check();
        }
        Ok(())
    }
}

pub(super) fn connect(ui: &Settings, state: &Rc<RefCell<Editor>>) {
    let v = ui.global::<View>();
    v.on_permissions(access::open_settings);
    v.on_reveal_app(|| {
        let app = NSBundle::mainBundle().bundleURL();
        NSWorkspace::sharedWorkspace()
            .activateFileViewerSelectingURLs(&NSArray::from_slice(&[app.as_ref()]));
    });
    let editor = state.clone();
    let weak = ui.as_weak();
    v.on_request(move || {
        let window = weak.unwrap();
        let view = window.global::<View>();
        let app = editor.borrow().profile.clone();
        if view.get_requestable() {
            let granted = access::allowed(&app, true);
            let mut editor = editor.borrow_mut();
            editor.runtime.requested = (!granted).then_some(app);
            editor.render(&view);
        }
    });
    let shared = state.clone();
    let weak = ui.as_weak();
    v.on_set_menu(move || {
        let ui = weak.unwrap();
        let v = ui.global::<View>();
        preferences::set_menu_visible(!v.get_menu_visible());
        shared.borrow().update_preferences(&v);
    });
    let shared = state.clone();
    let weak = ui.as_weak();
    v.on_set_login(move || {
        let ui = weak.unwrap();
        let v = ui.global::<View>();
        if let Err(e) = preferences::set_login(!v.get_login()) {
            show_error(&v, e);
        }
        shared.borrow().update_preferences(&v);
    });
}

pub(super) fn run(ui: &Settings, state: &Rc<RefCell<Editor>>) -> Result<()> {
    let weak = ui.as_weak();
    let editor = state.clone();
    // AppKit delivers the launch Apple event before the first normal iteration.
    Timer::single_shot(Duration::from_millis(40), move || {
        let runtime = &editor.borrow().runtime;
        if !runtime.menu.as_ref().is_some_and(Menu::login_launch)
            && let Some(window) = weak.upgrade()
        {
            let _ = window.show();
            menu::activate(runtime.main);
        }
    });
    slint::run_event_loop_until_quit()?;
    Ok(())
}
