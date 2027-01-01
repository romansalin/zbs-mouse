//! The editor owns the saved configuration, current selection and staged dialog.
//! Platform code only owns the OS integration and the active input session.
use super::*;
use slint::{ComponentHandle, Image, ModelRc, SharedString, Timer, TimerMode, VecModel};
use std::{cell::RefCell, collections::BTreeMap, rc::Rc, time::Instant};
use zbs_core::{Modifier, Shortcut};

mod actions;
mod labels;
#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "macos")]
use mac::Runtime;
#[cfg(not(target_os = "macos"))]
mod desktop;
#[cfg(not(target_os = "macos"))]
use desktop::Runtime;
#[cfg(debug_assertions)]
pub mod snapshots;

slint::include_modules!();

fn model<T: 'static + Clone>(items: impl Iterator<Item = T>) -> ModelRc<T> {
    Rc::new(VecModel::from(items.collect::<Vec<_>>())).into()
}

struct Editor {
    path: PathBuf,
    file: ConfigFile,
    config: Configuration,
    devices: Vec<DeviceInfo>,
    selected: usize,
    profile: String,
    layer: Option<Modifier>,
    controls: Vec<Control>,
    edit: Option<actions::Edit>,
    #[cfg(target_os = "macos")]
    scale: f32,
    apps: BTreeMap<String, (String, Image)>,
    runtime: Runtime,
}

impl Editor {
    fn new(path: PathBuf) -> Result<Self> {
        let (file, config) =
            ConfigFile::open(&path).with_context(|| format!("Cannot load {}", path.display()))?;
        validate_platform(&config)?;
        Ok(Self {
            path,
            file,
            config,
            devices: vec![],
            selected: 0,
            profile: COMMON.into(),
            layer: None,
            controls: vec![],
            edit: None,
            #[cfg(target_os = "macos")]
            scale: 0.,
            apps: BTreeMap::new(),
            runtime: Runtime::new()?,
        })
    }

    fn device(&self) -> Option<&DeviceInfo> {
        self.devices.get(self.selected)
    }

    fn mouse(&self) -> Mouse {
        let d = &self.devices[self.selected];
        self.config
            .mice
            .get(&d.id)
            .cloned()
            .unwrap_or_else(|| Mouse::new(&d.name))
    }

    fn profiles(&self) -> Vec<String> {
        let mut names = vec![COMMON.to_owned()];
        if let Some(device) = self.device()
            && let Some(mouse) = self.config.mice.get(&device.id)
        {
            names.extend(mouse.profiles.keys().filter(|id| *id != COMMON).cloned());
        }
        names
    }

    fn profile_title(&self, app: &str) -> String {
        self.apps
            .get(app)
            .map_or_else(|| app.into(), |(name, _)| name.clone())
    }

    fn select_device(&mut self, index: usize) {
        self.selected = index;
        self.layer = None;
        self.profile = COMMON.into();
        #[cfg(target_os = "macos")]
        if self.profiles().iter().any(|p| p == "com.apple.Safari") {
            self.profile = "com.apple.Safari".into();
        }
    }

    fn set_devices(&mut self, v: &View, devices: Vec<DeviceInfo>) {
        let current = self.device().map(|d| &d.path);
        let index = devices.iter().position(|d| Some(&d.path) == current);
        #[cfg(target_os = "macos")]
        let index = index.filter(|&i| {
            self.runtime.hardware.devices.is_empty()
                || self.runtime.hardware.devices.contains_key(&devices[i].id)
        });
        if self.devices != devices {
            v.set_detected(-1);
        }
        if self.devices != devices
            && matches!(
                v.get_sheet(),
                Sheet::Remove
                    | Sheet::Add
                    | Sheet::Rename
                    | Sheet::Mouse
                    | Sheet::Actions
                    | Sheet::Shortcut
                    | Sheet::Delete
            )
        {
            self.edit = None;
            v.set_sheet(Sheet::None);
            status(v, "The selection changed. Reopen the editor.");
        }
        self.devices = devices;
        if let Some(index) = index {
            self.selected = index;
        } else {
            self.select_device(0);
        }
        self.device_names(v);
        self.render(v);
    }

    fn device_names(&self, v: &View) {
        v.set_devices(model(self.devices.iter().map(|d| {
            if cfg!(windows) && d.id == "0000:0000" {
                return labels::text(v.get_locale(), "All Windows mice").into();
            }
            if self
                .devices
                .iter()
                .any(|other| d.path != other.path && d.name == other.name)
            {
                format!("{} · {}", d.name, d.path).into()
            } else {
                d.name.as_str().into()
            }
        })));
    }

    fn render(&mut self, v: &View) {
        let locale = v.get_locale();
        v.set_device_index(self.selected as i32);
        let Some(device) = self.device().cloned() else {
            self.controls.clear();
            v.set_device_hint(if cfg!(target_os = "linux") {
                labels::text(locale, "Check read access to the mouse in /dev/input.").into()
            } else {
                "".into()
            });
            v.set_profiles(ModelRc::default());
            v.set_rows(ModelRc::default());
            v.set_has_tilt(false);
            v.set_permission("".into());
            return;
        };
        let profiles = self.profiles();
        if !profiles.contains(&self.profile) {
            self.profile = COMMON.into();
        }
        #[cfg(target_os = "macos")]
        for id in profiles.iter().skip(1) {
            self.apps.entry(id.clone()).or_insert_with(|| {
                platform::applications::describe(id, self.scale)
                    .unwrap_or_else(|| (id.clone(), Image::default()))
            });
        }
        v.set_profiles(model(profiles.iter().map(|id| {
            ProfileRow {
                name: if id == COMMON {
                    labels::text(locale, "All apps").into()
                } else {
                    self.profile_title(id).into()
                },
                icon: self
                    .apps
                    .get(id)
                    .map(|(_, image)| image.clone())
                    .unwrap_or_default(),
            }
        })));
        v.set_profile_index(
            profiles
                .iter()
                .position(|id| id == &self.profile)
                .unwrap_or_default() as i32,
        );
        v.set_layer_index(
            self.layer
                .and_then(|layer| labels::MODS.iter().position(|&m| m == layer))
                .map_or(0, |i| i as i32 + 1),
        );
        let mouse = self.mouse();
        self.controls = Control::all()
            .filter(|c| device.controls.contains(c))
            .collect();
        #[cfg(target_os = "macos")]
        if self.runtime.hardware.devices.contains_key(&device.id) {
            self.controls = mouse.available(&device.controls);
        }
        v.set_mouse_enabled(mouse.enabled);
        v.set_has_tilt(
            self.controls
                .iter()
                .any(|c| matches!(c, Control::TiltLeft | Control::TiltRight)),
        );
        v.set_reversed(mouse.reverse_tilt);
        v.set_rows(actions::rows(
            &mouse,
            &self.controls,
            &self.profile,
            self.layer,
            locale,
        ));
        self.platform_details(v, &device, &mouse);
    }

    fn set_language(&mut self, v: &View, index: i32) {
        let locale = labels::resolve(index);
        v.set_locale(locale);
        self.device_names(v);
        v.set_language(index);
        v.set_languages(model(
            [
                labels::text(locale, "System"),
                "English",
                "Русский",
                "简体中文",
                "繁體中文",
            ]
            .into_iter()
            .map(SharedString::from),
        ));
        v.set_modifiers(model(
            std::iter::once(labels::text(locale, "None"))
                .chain(labels::MODS.into_iter().map(labels::symbol))
                .map(SharedString::from),
        ));
        v.set_manual_warning(labels::text(locale, MANUAL_WARNING).into());
        self.update_preferences(v);
        self.render(v);
    }

    fn change(&mut self, v: &View, mouse: Mouse) -> Result<()> {
        ensure!(!v.get_active(), "Stop to edit mappings.");
        ensure!(
            !v.get_blocked(),
            "Configuration changed on disk. Reload before saving."
        );
        let id = self.device().context("Choose a mouse")?.id.clone();
        let previous = self.config.mice.insert(id.clone(), mouse);
        if cfg!(target_os = "macos") {
            if let Err(e) = self.file.save(&self.config) {
                if let Some(old) = previous {
                    self.config.mice.insert(id, old);
                } else {
                    self.config.mice.remove(&id);
                }
                #[cfg(target_os = "macos")]
                self.block(v);
                return Err(e.into());
            }
            status(v, "");
        } else {
            v.set_dirty(true);
            status(v, "Unsaved changes");
        }
        self.render(v);
        Ok(())
    }

    fn add_profile(&mut self, v: &View, name: &str) -> Result<()> {
        ensure!(
            zbs_core::valid_name(name) && name != COMMON,
            "Enter an application name"
        );
        let mut mouse = self.mouse();
        if let Some(existing) = mouse.profile_name(name, cfg!(windows)) {
            self.profile = existing.to_owned();
        } else {
            let id = if cfg!(windows) {
                name.to_lowercase()
            } else {
                name.into()
            };
            #[cfg(target_os = "macos")]
            platform::applications::add_profile(&mut mouse, &id, &self.controls);
            #[cfg(not(target_os = "macos"))]
            mouse.profiles.entry(id.clone()).or_default();
            self.change(v, mouse)?;
            self.profile = id;
        }
        self.layer = None;
        v.set_settings(false);
        self.render(v);
        Ok(())
    }

    fn save(&mut self, v: &View) -> Result<()> {
        self.file.save(&self.config)?;
        v.set_dirty(false);
        status(v, "Saved");
        Ok(())
    }

    fn reload(&mut self, v: &View) -> Result<()> {
        #[cfg(target_os = "macos")]
        self.block(v);
        ensure!(
            self.path.try_exists()?,
            "The configuration file is missing."
        );
        let (file, config) = ConfigFile::open(&self.path)?;
        validate_platform(&config)?;
        self.config = config;
        self.file = file;
        self.edit = None;
        self.apps.clear();
        v.set_blocked(false);
        v.set_detected(-1);
        v.set_dirty(false);
        v.set_sheet(Sheet::None);
        status(v, "");
        self.refresh(v)
    }
}

fn status(v: &View, key: &str) {
    if v.get_blocked() {
        return;
    }
    v.set_error(false);
    v.set_status(labels::text(v.get_locale(), key).into());
}

fn show_error(v: &View, error: anyhow::Error) {
    let message = format!("{error:#}");
    let text = labels::text(v.get_locale(), &message);
    if v.get_modal() {
        v.set_sheet_error(text.into());
    } else {
        v.set_status(text.into());
        v.set_error(true);
    }
}

fn symbols(_scale: f32) -> Symbols {
    // Resolve the platform artwork once, before rendering the first frame.
    macro_rules! icon {
        ($system:literal,$svg:ident,$size:literal) => {{
            #[cfg(target_os = "macos")]
            {
                platform::applications::symbol($system, $size, _scale)
            }
            #[cfg(not(target_os = "macos"))]
            {
                const SVG: &[u8] = lucide_static_svg::Icon::$svg.svg_bytes();
                Image::load_from_svg_data(SVG).expect("embedded Lucide icon")
            }
        }};
    }
    Symbols {
        app: icon!("macwindow", AppWindow, 19),
        button: icon!("button.horizontal", RectangleHorizontal, 16),
        check: icon!("checkmark", Check, 16),
        close: icon!("xmark", X, 16),
        down: icon!("chevron.down", ChevronDown, 13),
        gear: icon!("gearshape", Settings, 16),
        left: icon!("arrow.left", ArrowLeft, 16),
        minus: icon!("minus", Minus, 16),
        mouse: icon!("computermouse.fill", Mouse, 38),
        panel: icon!("sidebar.left", PanelLeft, 16),
        pencil: icon!("pencil", Pencil, 16),
        plus: icon!("plus", Plus, 16),
        right: icon!("arrow.right", ArrowRight, 16),
        sliders: icon!("slider.horizontal.3", SlidersHorizontal, 19),
        wheel: icon!("computermouse", Mouse, 16),
    }
}

fn configure(ui: &Settings, ed: &mut Editor, language: &str) {
    let v = ui.global::<View>();
    let scale = ui.window().scale_factor();
    v.set_icons(symbols(scale));
    #[cfg(target_os = "macos")]
    {
        ed.scale = scale;
    }
    v.on_translate(|text, locale| labels::text(locale, &text).into());
    v.set_mac(cfg!(target_os = "macos"));
    v.set_linux(cfg!(target_os = "linux"));
    v.set_file(ed.path.display().to_string().into());
    v.set_auto_focus(automatic_focus());
    v.set_keys(model(
        Shortcut::KEYS
            .iter()
            .map(|key| labels::key_name(key).into()),
    ));
    v.set_app_example(
        if cfg!(windows) {
            "firefox.exe"
        } else if automatic_focus() {
            "WM_CLASS, e.g. Firefox"
        } else {
            "Profile name"
        }
        .into(),
    );
    let index = labels::LANGUAGES
        .iter()
        .position(|&s| s == language)
        .unwrap_or_default() as i32;
    ed.set_language(&v, index);
}

fn dispatch(
    state: &RefCell<Editor>,
    window: &Settings,
    action: impl FnOnce(&mut Editor, View) -> Result<()>,
) {
    // A native file picker can run a nested event loop. Ignore duplicate
    // callbacks until the original edit finishes.
    let Ok(mut editor) = state.try_borrow_mut() else {
        return;
    };
    let view = window.global::<View>();
    view.set_sheet_error("".into());
    if let Err(error) = action(&mut editor, view) {
        show_error(&window.global::<View>(), error);
    }
}

fn connect(ui: &Settings, state: &Rc<RefCell<Editor>>) {
    let v = ui.global::<View>();
    macro_rules! callback {
        ($hook:ident, |$e:ident,$view:ident $(,$arg:ident)*| $body:block) => {{
            let weak = ui.as_weak();
            let state = state.clone();
            v.$hook(move |$($arg),*| {
                if let Some(window) = weak.upgrade() {
                    dispatch(&state, &window, |$e, $view| $body);
                }
            });
        }}
    }
    callback!(on_refresh, |e, v| { e.refresh(&v) });
    callback!(on_pick_device, |e, v, i| {
        if e.devices.get(i as usize).is_some() {
            e.select_device(i as usize);
            v.set_detected(-1);
            e.render(&v);
        }
        Ok(())
    });
    callback!(on_pick_profile, |e, v, i| {
        if let Some(name) = e.profiles().get(i as usize) {
            e.profile.clone_from(name);
            v.set_settings(false);
            e.render(&v);
        }
        Ok(())
    });
    callback!(on_pick_layer, |e, v, i| {
        e.layer = labels::MODS.get((i - 1) as usize).copied();
        e.render(&v);
        Ok(())
    });
    callback!(on_open_sheet, |e, v, sheet, i| {
        e.open_sheet(&v, sheet, i)
    });
    callback!(on_accept, |e, v| { e.accept(&v) });
    callback!(on_filter, |e, v, text| {
        e.filter(&v, &text);
        Ok(())
    });
    callback!(on_choose, |e, v, i, edit| { e.choose(&v, i, edit) });
    callback!(on_add, |e, v| {
        #[cfg(target_os = "macos")]
        if let Some(id) = platform::applications::choose(e.runtime.main)? {
            e.add_profile(&v, &id)?;
        }
        #[cfg(not(target_os = "macos"))]
        e.open_sheet(&v, Sheet::Add, -1)?;
        Ok(())
    });
    callback!(on_enable_mouse, |e, v| {
        let mut mouse = e.mouse();
        mouse.enabled = !mouse.enabled;
        e.change(&v, mouse)
    });
    callback!(on_reverse_tilt, |e, v| {
        let mut mouse = e.mouse();
        mouse.reverse_tilt = !mouse.reverse_tilt;
        e.change(&v, mouse)
    });
    callback!(on_save, |e, v| { e.save(&v) });
    callback!(on_toggle, |e, v| { e.toggle(&v) });
    callback!(on_set_language, |e, v, i| {
        if let Some(name) = labels::LANGUAGES.get(i as usize) {
            e.persist_language(name)?;
            e.set_language(&v, i);
        }
        Ok(())
    });
    callback!(on_show_file, |e, _v| { e.show_file() });
    callback!(on_check, |e, v| { e.check(&v) });
    callback!(on_set_automatic, |e, v| { e.automatic(&v) });
    #[cfg(target_os = "macos")]
    mac::connect(ui, state);
    v.on_link(|path| {
        if matches!(path.as_str(), "" | "issues" | "blob/main/LICENSE") {
            let _ = webbrowser::open(&format!("https://github.com/romansalin/zbs-mouse/{path}"));
        }
    });
    let weak = ui.as_weak();
    v.on_quit(move || {
        if let Some(window) = weak.upgrade() {
            let v = window.global::<View>();
            if v.get_dirty() {
                v.set_sheet(Sheet::Discard);
            } else {
                let _ = slint::quit_event_loop();
            }
        }
    });
    let weak = ui.as_weak();
    ui.window().on_close_requested(move || {
        use slint::CloseRequestResponse::*;
        let ui = weak.unwrap();
        let v = ui.global::<View>();
        if v.get_modal() {
            v.invoke_cancel();
            KeepWindowShown
        } else if v.get_dirty() {
            v.set_sheet(Sheet::Discard);
            KeepWindowShown
        } else {
            HideWindow
        }
    });
}

pub fn open(path: PathBuf) -> Result<()> {
    let loaded = Editor::new(path);
    #[cfg(not(windows))]
    if let Err(error) = &loaded
        && let Ok(dialog) = LoadError::new()
    {
        dialog.set_message(format!("{error:#}").into());
        let _ = dialog.run();
    }
    let mut editor = loaded?;
    let ui = Settings::new()?;
    let language = editor.language();
    configure(&ui, &mut editor, &language);
    let state = Rc::new(RefCell::new(editor));
    connect(&ui, &state);
    let v = ui.global::<View>();
    if let Err(e) = state.borrow_mut().start(&ui) {
        show_error(&v, e);
    }
    let timer = Timer::default();
    let weak = ui.as_weak();
    let shared = state.clone();
    timer.start(TimerMode::Repeated, Duration::from_millis(100), move || {
        if let Some(window) = weak.upgrade()
            && let Ok(mut editor) = shared.try_borrow_mut()
        {
            let v = window.global::<View>();
            if let Err(e) = editor.poll(&window, &v) {
                show_error(&v, e);
            }
        }
    });
    #[cfg(target_os = "macos")]
    let result = mac::run(&ui, &state);
    #[cfg(not(target_os = "macos"))]
    let result = ui.run();
    timer.stop();
    state.borrow_mut().shutdown();
    result?;
    Ok(())
}
