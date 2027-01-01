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
use std::{io::BufWriter, path::Path};

fn save(ui: &Settings, file: &Path) -> Result<()> {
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

struct Offscreen;

impl Platform for Offscreen {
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
    slint::platform::set_platform(Box::new(Offscreen))?;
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
        path: "046d:b03e".into(),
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
