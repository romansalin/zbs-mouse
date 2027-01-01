use super::*;
use slint::{ComponentHandle, ModelRc, SharedString, Timer, TimerMode, VecModel};
use std::{cell::RefCell, rc::Rc, sync::mpsc, thread};
use zbs_core::{Modifier, Shortcut};

slint::include_modules!();

const ACTIONS: &[(&str, Option<Action>)] = &[
    ("Use default", None),
    ("Pass through", Some(Action::Passthrough)),
    ("Disable", Some(Action::Disabled)),
    ("Custom shortcut…", Some(Action::Custom)),
    ("New tab", Some(Action::NewTab)),
    ("Close tab", Some(Action::CloseTab)),
    ("Reopen tab", Some(Action::ReopenTab)),
    ("Previous tab", Some(Action::PreviousTab)),
    ("Next tab", Some(Action::NextTab)),
    ("Back", Some(Action::Back)),
    ("Forward", Some(Action::Forward)),
    ("Reload", Some(Action::Reload)),
    ("Address bar", Some(Action::Address)),
    ("Copy", Some(Action::Copy)),
    ("Paste", Some(Action::Paste)),
    ("Cut", Some(Action::Cut)),
    ("Select all", Some(Action::SelectAll)),
    ("Undo", Some(Action::Undo)),
    ("Redo", Some(Action::Redo)),
    ("Find", Some(Action::Find)),
    ("New window", Some(Action::NewWindow)),
    ("Fullscreen", Some(Action::Fullscreen)),
];

fn model<T: 'static + Clone>(values: impl Iterator<Item = T>) -> ModelRc<T> {
    Rc::new(VecModel::from(values.collect::<Vec<_>>())).into()
}

fn choices(layer: Option<Modifier>) -> impl Iterator<Item = (&'static str, Option<Action>)> {
    ACTIONS
        .iter()
        .copied()
        .filter(move |(_, action)| action.is_none_or(|a| Binding::new(a).supports_layer(layer)))
}

fn parse_shortcut(text: &str) -> Result<Shortcut> {
    let mut parts = text.split('+').map(str::trim).collect::<Vec<_>>();
    let raw = parts.pop().context("Missing key")?.to_uppercase();
    let key = match raw.as_str() {
        "ENTER" | "RETURN" => "Return",
        "SPACE" => "Space",
        "TAB" => "Tab",
        "ESC" => "Esc",
        "LEFT" => "←",
        "RIGHT" => "→",
        "DOWN" => "↓",
        "UP" => "↑",
        "HOME" => "Home",
        "END" => "End",
        "BACKSPACE" => "Delete",
        "DELETE" | "DEL" => bail!("Forward Delete is unavailable. Use Backspace to delete left."),
        "PAGE UP" => "Page Up",
        "PAGE DOWN" => "Page Down",
        _ => &raw,
    };
    let mut mods = Vec::new();
    for m in parts {
        mods.push(match m.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => Modifier::Control,
            "shift" => Modifier::Shift,
            "alt" => Modifier::Option,
            "win" | "super" => Modifier::Command,
            _ => bail!("Use Ctrl, Alt, Shift or Super with a key."),
        });
    }
    let result = Shortcut::new(key, &mods);
    ensure!(result.valid(), "Invalid shortcut. Try Ctrl+Shift+P.");
    Ok(result)
}

fn shortcut_text(binding: Option<Binding>) -> String {
    let Some(b) = binding else {
        return String::new();
    };
    let Some(s) = b.resolved() else {
        return match b.action {
            Action::Disabled => "Disabled".into(),
            Action::Passthrough => String::new(),
            _ => "Unavailable".into(),
        };
    };
    let mut parts: Vec<_> = s
        .modifiers
        .iter()
        .map(|m| match m {
            Modifier::Control => "Ctrl",
            Modifier::Shift => "Shift",
            Modifier::Option => "Alt",
            Modifier::Command => "Super",
        })
        .collect();
    parts.push(if s.key == "Delete" {
        "Backspace"
    } else {
        &s.key
    });
    parts.join("+")
}

fn label(control: Control) -> String {
    match control {
        Control::Back => "Button 4 · Back".into(),
        Control::Forward => "Button 5 · Forward".into(),
        Control::Middle => "Middle click".into(),
        Control::TiltLeft => "Scroll left".into(),
        Control::TiltRight => "Scroll right".into(),
        Control::Extra(n) => format!("Button {n}"),
    }
}

struct Engine {
    stop: Arc<AtomicBool>,
    thread: thread::JoinHandle<Result<()>>,
    ready: mpsc::Receiver<()>,
}

struct Editor {
    config: Configuration,
    file: ConfigFile,
    devices: Vec<DeviceInfo>,
    selected: usize,
    profile: String,
    layer: Option<Modifier>,
    engine: Option<Engine>,
}

impl Editor {
    fn mouse(&mut self) -> &mut Mouse {
        let device = &self.devices[self.selected];
        self.config
            .mice
            .entry(device.id.clone())
            .or_insert_with(|| Mouse::new(&device.name))
    }

    fn profile_names(&self) -> Vec<String> {
        let mut names = vec![COMMON.into()];
        if let Some(device) = self.devices.get(self.selected)
            && let Some(mouse) = self.config.mice.get(&device.id)
        {
            names.extend(
                mouse
                    .profiles
                    .keys()
                    .filter(|k| k.as_str() != COMMON)
                    .cloned(),
            );
        }
        names
    }

    fn refresh(&mut self, ui: &Settings) -> Result<()> {
        let devices = platform::devices()?;
        let path = self.devices.get(self.selected).map(|d| &d.path);
        self.selected = devices
            .iter()
            .position(|d| Some(&d.path) == path)
            .unwrap_or_default();
        self.devices = devices;
        ui.set_devices(model(self.devices.iter().map(|d| {
            if self
                .devices
                .iter()
                .any(|other| other.name == d.name && other.path != d.path)
            {
                format!("{} · {}", d.name, d.path).into()
            } else {
                d.name.as_str().into()
            }
        })));
        ui.set_device_index(self.selected as i32);
        self.profile = COMMON.into();
        if !ui.get_dirty() {
            let status = if self.devices.is_empty() {
                if cfg!(target_os = "linux") {
                    "Check read access to the mouse in /dev/input."
                } else {
                    ""
                }
            } else {
                "Choose a mapping and press Start"
            };
            ui.set_status(status.into());
        }
        self.render(ui);
        Ok(())
    }

    fn render(&self, ui: &Settings) {
        let Some(device) = self.devices.get(self.selected) else {
            ui.set_device_id("".into());
            ui.set_profiles(ModelRc::default());
            ui.set_rows(ModelRc::default());
            return;
        };
        let profiles = self.profile_names();
        ui.set_profile_index(
            profiles
                .iter()
                .position(|s| s == &self.profile)
                .unwrap_or_default() as i32,
        );
        ui.set_profiles(model(profiles.iter().map(|v| v.as_str().into())));
        let fresh = Mouse::new(&device.name);
        let mouse = self.config.mice.get(&device.id).unwrap_or(&fresh);
        let title = if cfg!(windows) {
            "One profile applies to every Windows mouse".to_owned()
        } else {
            format!("{}   ·   {}", device.id, device.path)
        };
        ui.set_device_id(title.into());
        ui.set_mouse_enabled(mouse.enabled);
        ui.set_has_tilt(device.controls.contains(&Control::TiltLeft));
        ui.set_reversed(mouse.reverse_tilt);
        ui.set_actions(model(
            choices(self.layer).map(|(label, _)| SharedString::from(label)),
        ));
        let rules = mouse.profiles.get(&self.profile);
        ui.set_rows(model(device.controls.iter().map(|&control| {
            let slot = control.slot(self.layer);
            let action = rules.and_then(|r| r.get(&slot)).map(|b| b.action);
            let name = mouse
                .control_names
                .get(&control.to_string())
                .cloned()
                .unwrap_or_else(|| label(control));
            let resolved = mouse.binding(&self.profile, control, self.layer);
            let choice = choices(self.layer).position(|(_, a)| a == action);
            RuleRow {
                label: name.into(),
                choice: choice.unwrap_or(1) as i32,
                shortcut: if choice.is_none()
                    || resolved
                        .as_ref()
                        .is_some_and(|b| !b.supports_layer(self.layer))
                {
                    "Unavailable".into()
                } else {
                    shortcut_text(resolved).into()
                },
            }
        })));
    }

    fn changed(&self, ui: &Settings) {
        ui.set_dirty(true);
        ui.set_status("Unsaved changes".into());
        self.render(ui);
    }

    fn bind(&mut self, ui: &Settings, i: i32, value: Option<Binding>) -> bool {
        if value
            .as_ref()
            .is_some_and(|b| !b.supports_layer(self.layer))
        {
            self.render(ui);
            ui.set_status("Choose a shortcut that includes the held modifier.".into());
            return false;
        }
        let Some(control) = self
            .devices
            .get(self.selected)
            .and_then(|d| d.controls.get(i as usize))
        else {
            return false;
        };
        let slot = control.slot(self.layer);
        let name = self.profile.clone();
        let p = self.mouse().profiles.entry(name).or_default();
        if let Some(binding) = value {
            p.insert(slot, binding);
        } else {
            p.remove(&slot);
        }
        self.changed(ui);
        true
    }

    fn save(&mut self, ui: &Settings) -> Result<()> {
        self.file.save(&self.config)?;
        ui.set_dirty(false);
        ui.set_status("Saved".into());
        Ok(())
    }

    fn toggle(&mut self, ui: &Settings) -> Result<()> {
        if let Some(engine) = &self.engine {
            engine.stop.store(true, Ordering::Relaxed);
            ui.set_status("Stopping…".into());
            return Ok(());
        }
        let device = self
            .devices
            .get(self.selected)
            .context("Choose a mouse")?
            .clone();
        let profile =
            (ui.get_fixed_profile() || !ui.get_auto_focus()).then(|| self.profile.clone());
        let stop = Arc::new(AtomicBool::new(false));
        let session = Session::new(device, &self.config, profile, stop.clone())?;
        if ui.get_dirty() {
            self.save(ui)?;
        }
        let (tx, ready) = mpsc::channel();
        let thread = thread::spawn(move || {
            platform::run(session, || {
                let _ = tx.send(());
            })
        });
        self.engine = Some(Engine {
            stop,
            thread,
            ready,
        });
        ui.set_status("Starting…".into());
        ui.set_active(true);
        Ok(())
    }

    fn poll(&mut self, ui: &Settings) {
        let Some(engine) = self.engine.as_ref() else {
            return;
        };
        if engine.ready.try_recv().is_ok() {
            ui.set_status("Active · Stop to edit mappings".into());
        }
        if engine.thread.is_finished() {
            ui.set_active(false);
            if let Some(engine) = self.engine.take() {
                ui.set_status(match engine.thread.join() {
                    Ok(Ok(())) => "Stopped".into(),
                    Ok(Err(e)) => format!("{e:#}").into(),
                    Err(_) => "Input worker failed".into(),
                });
            }
        }
    }

    fn shutdown(&mut self) {
        if let Some(engine) = self.engine.take() {
            engine.stop.store(true, Ordering::Relaxed);
            let _ = engine.thread.join();
        }
    }
}

pub fn open(path: PathBuf) -> Result<()> {
    let loaded = ConfigFile::open(&path).with_context(|| format!("Cannot load {}", path.display()));
    // Linux desktop launchers may hide stderr. Never replace an unreadable
    // configuration with an editable empty one.
    #[cfg(target_os = "linux")]
    if let Err(error) = &loaded
        && let Ok(dialog) = LoadError::new()
    {
        dialog.set_message(format!("{error:#}").into());
        let _ = dialog.run();
    }
    let (file, config) = loaded?;
    validate_platform(&config)?;
    let state = Rc::new(RefCell::new(Editor {
        config,
        file,
        devices: Vec::new(),
        selected: 0,
        profile: COMMON.into(),
        layer: None,
        engine: None,
    }));
    let ui = Settings::new()?;
    let focus = automatic_focus();
    ui.set_auto_focus(focus);
    ui.set_has_modifiers(focus);
    ui.set_manual_warning(MANUAL_WARNING.into());
    ui.set_physical_keys(cfg!(target_os = "linux"));
    ui.set_app_example(
        if cfg!(windows) {
            "firefox.exe"
        } else if focus {
            "WM_CLASS, e.g. Firefox"
        } else {
            "Profile name"
        }
        .into(),
    );
    let window = ui.as_weak();
    ui.window().on_close_requested(move || {
        let w = window.unwrap();
        if w.get_dirty() || w.get_editing_shortcut() {
            w.set_confirm_close(true);
            slint::CloseRequestResponse::KeepWindowShown
        } else {
            slint::CloseRequestResponse::HideWindow
        }
    });
    ui.on_discard_and_close(|| {
        let _ = slint::quit_event_loop();
    });
    if let Err(e) = state.borrow_mut().refresh(&ui) {
        ui.set_status(e.to_string().into());
    }

    // The callbacks own only weak handles to the window. Keep the worker alive
    // until its grab or hook is released, including on close.
    macro_rules! callback {
        ($hook:ident, |$ed:ident,$view:ident $(,$arg:ident)*| $body:block) => {{
            let weak=ui.as_weak();
            let state=state.clone();
            ui.$hook(move |$($arg),*| {
                let $view=weak.unwrap();
                let $ed=&mut *state.borrow_mut();
                $body
            });
        }}
    }
    callback!(on_refresh, |e, w| {
        if let Err(err) = e.refresh(&w) {
            w.set_status(err.to_string().into());
        }
    });
    callback!(on_pick_device, |e, w, i| {
        if e.devices.get(i as usize).is_some() {
            e.selected = i as usize;
            e.profile = COMMON.into();
            e.render(&w);
        }
    });
    callback!(on_pick_profile, |e, w, i| {
        if let Some(name) = e.profile_names().get(i as usize) {
            e.profile.clone_from(name);
            e.render(&w);
        }
    });
    callback!(on_pick_layer, |e, w, i| {
        e.layer = Modifier::ALL.get((i - 1) as usize).copied();
        e.render(&w);
    });
    callback!(on_add_profile, |e, w, name| {
        if e.devices.is_empty() {
            return;
        }
        let name = name.trim();
        if !zbs_core::valid_name(name) || name == COMMON {
            w.set_status("Enter an application name".into());
            return;
        }
        if let Some(existing) = profile_name(e.mouse(), name, cfg!(windows)).map(str::to_owned) {
            e.profile = existing;
            e.render(&w);
            return;
        }
        let name = if cfg!(windows) {
            name.to_lowercase()
        } else {
            name.to_owned()
        };
        e.mouse().profiles.entry(name.clone()).or_default();
        e.profile = name;
        e.changed(&w);
    });
    callback!(on_remove_profile, |e, w| {
        if e.profile != COMMON && !e.devices.is_empty() {
            let name = std::mem::replace(&mut e.profile, COMMON.into());
            e.mouse().profiles.remove(&name);
            e.mouse().named_shortcuts.remove(&name);
            e.changed(&w);
        }
    });
    callback!(on_map_button, |e, w, i, choice| {
        if let Some((_, action)) = choices(e.layer).nth(choice as usize) {
            e.bind(&w, i, action.map(Binding::new));
        }
    });
    callback!(on_custom_shortcut, |e, w, i, text| {
        match parse_shortcut(&text) {
            Ok(s) => e.bind(&w, i, Some(Binding::custom(s))),
            Err(err) => {
                w.set_status(err.to_string().into());
                false
            }
        }
    });
    callback!(on_reverse_tilt, |e, w, value| {
        if e.devices.is_empty() {
            return;
        }
        e.mouse().reverse_tilt = value;
        e.changed(&w);
    });
    callback!(on_enable_mouse, |e, w, value| {
        if e.devices.is_empty() {
            return;
        }
        e.mouse().enabled = value;
        e.changed(&w);
    });
    callback!(on_save, |e, w| {
        if let Err(err) = e.save(&w) {
            w.set_status(err.to_string().into());
        }
    });
    callback!(on_toggle, |e, w| {
        if let Err(err) = e.toggle(&w) {
            w.set_status(err.to_string().into());
        }
    });
    let timer = Timer::default();
    let weak = ui.as_weak();
    let model = state.clone();
    #[cfg(windows)]
    let first_frame = std::cell::Cell::new(true);
    timer.start(TimerMode::Repeated, Duration::from_millis(120), move || {
        if let Some(w) = weak.upgrade() {
            #[cfg(windows)]
            if first_frame.get() && w.window().size().width > 0 {
                first_frame.set(false);
                platform::fit_window(w.window());
            }
            model.borrow_mut().poll(&w);
        }
    });
    let result = ui.run();
    state.borrow_mut().shutdown();
    result?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_shortcuts_without_arbitrary_commands() {
        assert_eq!(
            parse_shortcut("Ctrl + Shift + p").unwrap(),
            Shortcut::new("P", &[Modifier::Control, Modifier::Shift])
        );
        assert_eq!(parse_shortcut("Alt+Left").unwrap().key, "←");
        assert_eq!(parse_shortcut("Ctrl+Backspace").unwrap().key, "Delete");
        for text in [
            "",
            "Ctrl+Ctrl+T",
            "shell",
            "Ctrl+",
            "F13",
            "Ctrl+Delete",
            "Del",
        ] {
            assert!(parse_shortcut(text).is_err());
        }
    }
}
