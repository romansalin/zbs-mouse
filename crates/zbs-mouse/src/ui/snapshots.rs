//! Deterministic Debug captures of this window's own pixels. Do not start a
//! remapper, change system settings or read the user's profile for screenshots.
use super::*;
use slint::{
    Model,
    platform::{
        Platform, PlatformError, WindowAdapter, WindowEvent,
        software_renderer::{MinimalSoftwareWindow, RepaintBufferType},
    },
};
use std::{cell::Cell, io::BufWriter, path::Path, time::Duration};

fn save_frame(ui: &Settings, file: &Path) -> Result<()> {
    let pixels = ui.window().take_snapshot()?;
    let mut encoder = png::Encoder::new(
        BufWriter::new(fs::File::create(file)?),
        pixels.width(),
        pixels.height(),
    );
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(pixels.as_bytes())?;
    writer.finish()?;
    println!(
        "{} × {}  {}",
        pixels.width(),
        pixels.height(),
        file.display()
    );
    Ok(())
}

struct Offscreen(Rc<Cell<Duration>>);

impl Platform for Offscreen {
    fn duration_since_start(&self) -> Duration {
        self.0.get()
    }

    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        Ok(MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer))
    }
}

fn resize(ui: &Settings, width: f32, height: f32, scale_factor: f32) {
    ui.window()
        .dispatch_event(WindowEvent::ScaleFactorChanged { scale_factor });
    ui.window().set_size(slint::LogicalSize::new(width, height));
}

pub fn capture(dir: PathBuf) -> Result<()> {
    fs::create_dir_all(&dir)?;
    let clock = Rc::new(Cell::new(Duration::ZERO));
    slint::platform::set_platform(Box::new(Offscreen(clock.clone())))?;
    let save = |ui: &Settings, file: &Path| {
        // Render once to start transitions, then capture the settled state.
        ui.window().take_snapshot()?;
        clock.set(clock.get() + Duration::from_secs(1));
        slint::platform::update_timers_and_animations();
        save_frame(ui, file)
    };
    let temp = tempfile::tempdir()?;
    let mut editor = Editor::new(temp.path().join("fixture.json"))?;
    let ui = &Settings::new()?;
    let height = if cfg!(target_os = "macos") {
        586.
    } else {
        636.
    };
    resize(ui, 860., height, 2.);
    configure(ui, &mut editor, "en");
    ui.show()?;
    let v = ui.global::<View>();
    let device = DeviceInfo {
        id: "046d:b03e".into(),
        path: if cfg!(target_os = "linux") {
            "/dev/input/event4"
        } else {
            "046d:b03e"
        }
        .into(),
        name: "MX Ergo S".into(),
        controls: vec![
            Control::TiltLeft,
            Control::TiltRight,
            Control::Middle,
            Control::Back,
            Control::Forward,
        ],
    };
    let mut mouse = Mouse::new(&device.name);
    let app = if cfg!(target_os = "macos") {
        "com.apple.Safari"
    } else if cfg!(windows) {
        "firefox.exe"
    } else {
        "Firefox"
    };
    let profile = mouse.profiles.entry(app.into()).or_default();
    for (control, action) in [
        ("middle", Action::NewTab),
        ("back", Action::Back),
        ("forward", Action::Forward),
        ("tiltLeft", Action::PreviousTab),
        ("tiltRight", Action::NextTab),
    ] {
        profile.insert(control.into(), Binding::new(action));
    }
    if cfg!(target_os = "macos") {
        for id in ["com.google.Chrome", "com.googlecode.iterm2"] {
            mouse.profiles.entry(id.into()).or_default();
        }
    }
    editor.config.mice.insert(device.id.clone(), mouse);
    editor.set_devices(&v, vec![device]);
    editor.profile = app.into();
    ui.invoke_set_dark(true);
    for (i, name) in labels::LANGUAGES.iter().enumerate().skip(1) {
        editor.set_language(&v, i as i32);
        if cfg!(target_os = "macos") {
            v.set_device_hint(labels::text(i as i32, "Try a button here").into());
        }
        save(ui, &dir.join(format!("profile-sidebar-{name}.png")))?;
    }
    editor.set_language(&v, 2);
    if cfg!(target_os = "macos") {
        v.set_device_hint(labels::text(2, "Try a button here").into());
    }
    resize(ui, 860., height, 1.);
    #[cfg(target_os = "macos")]
    {
        editor.rescale(&v, 1.);
        v.set_device_hint(labels::text(2, "Try a button here").into());
    }
    save(ui, &dir.join("normal.png"))?;
    resize(ui, 752., 490., 1.);
    save(ui, &dir.join("compact.png"))?;
    resize(ui, 640., 420., 1.);
    save(ui, &dir.join("minimum.png"))?;
    resize(ui, 1280., 780., 1.);
    save(ui, &dir.join("large.png"))?;
    resize(ui, 860., height, 2.);
    #[cfg(target_os = "macos")]
    {
        editor.rescale(&v, 2.);
        v.set_device_hint(labels::text(2, "Try a button here").into());
    }
    let middle = editor
        .controls
        .iter()
        .position(|c| *c == Control::Middle)
        .context("Missing middle button")?;
    let state = Rc::new(RefCell::new(editor));
    connect(ui, &state);
    v.invoke_open_sheet(Sheet::Actions, middle as i32);
    save(ui, &dir.join("actions.png"))?;
    v.invoke_filter("восстановить вкладку".into());
    ensure!(
        v.get_choices().row_count() == 1,
        "Could not find the translated alias"
    );
    let reopen = v.get_choices().row_data(0).unwrap().index;
    let chord = if cfg!(target_os = "macos") {
        "cmd+t"
    } else {
        "ctrl+t"
    };
    v.invoke_filter(chord.into());
    ensure!(
        v.get_choices().row_count() == 1 && v.get_choices().row_data(0).unwrap().selected,
        "The shortcut must match New tab only"
    );
    v.invoke_filter("zoom".into());
    ensure!(v.get_choices().row_count() == 3, "Missing zoom actions");
    save(ui, &dir.join("zoom.png"))?;
    v.invoke_filter("Палитра команд".into());
    ensure!(v.get_choices().row_count() == 0);
    save(ui, &dir.join("empty-search.png"))?;
    v.invoke_create_shortcut(v.get_action_search());
    ensure!(v.get_sheet() == Sheet::Shortcut && v.get_draft() == "Палитра команд");
    ensure!(v.get_key_index() == -1);
    save(ui, &dir.join("choose-key.png"))?;
    v.invoke_accept();
    ensure!(v.get_sheet() == Sheet::Shortcut && !v.get_sheet_error().is_empty());
    v.invoke_cancel();
    v.invoke_open_sheet(Sheet::Actions, middle as i32);
    v.invoke_filter(labels::text(2, "Custom shortcut…").into());
    let custom = v
        .get_choices()
        .row_data(0)
        .context("Missing custom action")?;
    v.invoke_choose(custom.index, false);
    ensure!(
        v.get_sheet() == Sheet::Shortcut,
        "Shortcut editor did not open"
    );
    save(ui, &dir.join("shortcut.png"))?;
    v.invoke_cancel();
    // Exercise the optional second action independently of the host display server.
    let auto = v.get_auto_focus();
    v.set_auto_focus(true);
    v.invoke_open_sheet(Sheet::Actions, middle as i32);
    ensure!(v.get_free_keys().row_count() == 4);
    v.set_sheet(Sheet::HeldKey);
    save(ui, &dir.join("held-key.png"))?;
    v.invoke_open_held(middle as i32, 2);
    ensure!(v.get_held_index() == 2);
    v.invoke_choose(reopen, false);
    ensure!(v.get_sheet() == Sheet::None, "{}", v.get_sheet_error());
    let row = v.get_rows().row_data(middle).unwrap();
    ensure!(row.extra.row_count() == 1 && row.action == labels::text(2, "New tab"));
    ensure!(row.extra.row_data(0).unwrap().key == 2);
    if cfg!(target_os = "macos") {
        v.set_device_hint(labels::text(2, "Try a button here").into());
    }
    save(ui, &dir.join("extra-action.png"))?;
    resize(ui, 640., 420., 1.);
    save(ui, &dir.join("extra-compact.png"))?;
    v.invoke_open_sheet(Sheet::Actions, middle as i32);
    ensure!(v.get_free_keys().row_count() == 3);
    v.invoke_cancel();
    v.invoke_open_held(middle as i32, 2);
    v.invoke_filter("New tab".into());
    let found = v.get_choices().row_data(0).context("Missing New tab")?;
    ensure!(
        found.reason.is_empty() == cfg!(target_os = "macos")
            && found.enabled == found.reason.is_empty()
    );
    save(ui, &dir.join("held-search.png"))?;
    if !cfg!(target_os = "macos") {
        v.invoke_choose(found.index, false);
        ensure!(v.get_sheet() == Sheet::Actions && !v.get_sheet_error().is_empty());
        ensure!(v.get_rows().row_data(middle).unwrap().extra.row_count() == 1);
    }
    v.invoke_filter("".into());
    v.invoke_choose(0, false);
    ensure!(v.get_rows().row_data(middle).unwrap().extra.row_count() == 0);
    check_extra_actions(&v, middle, reopen)?;
    v.set_auto_focus(auto);
    resize(ui, 860., height, 2.);
    v.set_settings(true);
    save(ui, &dir.join("settings.png"))?;
    v.set_settings(false);
    ui.invoke_set_dark(false);
    state.borrow_mut().set_language(&v, 1);
    if cfg!(target_os = "macos") {
        v.set_device_hint(labels::text(1, "Try a button here").into());
    }
    save(ui, &dir.join("light.png"))?;
    v.invoke_open_sheet(Sheet::About, -1);
    ensure!(v.get_sheet() == Sheet::About, "About dialog did not open");
    save(ui, &dir.join("about.png"))?;
    v.invoke_cancel();

    // Exercise the same callbacks as the visible editor with an isolated profile.
    let query = if cfg!(target_os = "macos") {
        "cmd+p"
    } else {
        "ctrl+p"
    };
    v.invoke_open_sheet(Sheet::Actions, middle as i32);
    v.invoke_filter(query.into());
    ensure!(v.get_choices().row_count() == 0);
    v.invoke_create_shortcut(v.get_action_search());
    ensure!(v.get_draft().is_empty() && v.get_sheet() == Sheet::Shortcut);
    ensure!(Shortcut::KEYS[v.get_key_index() as usize] == "P");
    v.invoke_accept();
    ensure!(v.get_sheet() == Sheet::None, "{}", v.get_sheet_error());
    v.invoke_open_sheet(Sheet::Actions, middle as i32);
    v.invoke_filter(query.into());
    let current = v
        .get_choices()
        .row_data(0)
        .context("Missing saved shortcut")?;
    ensure!(current.selected && current.index == custom.index && !current.named);
    v.invoke_cancel();
    v.invoke_open_sheet(Sheet::Actions, middle as i32);
    v.invoke_choose(custom.index, false);
    v.set_draft("Test action".into());
    v.set_ctrl(true);
    v.invoke_accept();
    ensure!(v.get_sheet() == Sheet::None, "{}", v.get_sheet_error());
    v.invoke_save();
    let (_, saved) = ConfigFile::open(&state.borrow().path)?;
    let rule = &saved.mice["046d:b03e"].profiles[app]["middle"];
    ensure!(
        rule.shortcut_name.as_deref() == Some("Test action"),
        "Shortcut did not persist"
    );
    v.invoke_open_sheet(Sheet::Actions, middle as i32);
    v.invoke_filter("Test action".into());
    let named = v
        .get_choices()
        .row_data(0)
        .context("Missing named action")?;
    ensure!(named.named && named.selected);
    v.invoke_choose(named.index, true);
    ensure!(v.get_editing_named() && v.get_draft() == "Test action");
    v.invoke_cancel();
    v.invoke_open_sheet(Sheet::Rename, middle as i32);
    state.borrow_mut().set_devices(&v, vec![]);
    ensure!(
        !v.get_modal() && v.get_rows().row_count() == 0,
        "A disconnected control is still editable"
    );
    #[cfg(target_os = "macos")]
    {
        fs::write(&state.borrow().path, "invalid")?;
        v.invoke_open_sheet(Sheet::Reload, -1);
        ensure!(
            v.get_blocked() && v.get_error(),
            "An invalid reload did not stop mappings"
        );
    }
    Ok(())
}

fn check_extra_actions(v: &View, middle: usize, reopen: i32) -> Result<()> {
    let app = v.get_profile_index();
    let row = || v.get_rows().row_data(middle).unwrap();
    let extra = || row().extra.row_data(0).unwrap();
    let button = middle as i32;
    v.invoke_pick_profile(0);
    v.invoke_open_held(button, 2);
    v.invoke_choose(reopen, false);
    ensure!(!extra().inherited);
    v.invoke_pick_profile(app);
    ensure!(extra().inherited && !extra().shortcut.is_empty());
    v.invoke_open_held(button, 2);
    v.invoke_filter("System default".into());
    let pass = v
        .get_choices()
        .row_data(0)
        .context("Missing pass-through")?;
    v.invoke_choose(pass.index, false);
    ensure!(!extra().inherited && extra().shortcut.is_empty());
    v.invoke_open_held(button, 2);
    v.invoke_choose(0, false);
    ensure!(extra().inherited);

    v.invoke_open_held(button, 0);
    v.invoke_filter("Reset zoom".into());
    let reset = v.get_choices().row_data(0).context("Missing Reset zoom")?;
    v.invoke_choose(reset.index, false);
    ensure!(row().extra.row_count() == 2 && extra().key == 0);
    ensure!(extra().shortcut.ends_with('0'));
    v.set_auto_focus(false);
    v.invoke_open_held(button, 0);
    ensure!(v.get_sheet() == Sheet::None && row().extra.row_count() == 2);
    v.set_auto_focus(true);
    v.invoke_open_held(button, 0);
    v.invoke_choose(0, false);
    ensure!(row().extra.row_count() == 1 && extra().inherited);
    v.invoke_pick_profile(0);
    v.invoke_open_held(button, 2);
    v.invoke_choose(0, false);
    v.invoke_pick_profile(app);
    ensure!(row().extra.row_count() == 0 && row().action == labels::text(2, "New tab"));
    Ok(())
}
