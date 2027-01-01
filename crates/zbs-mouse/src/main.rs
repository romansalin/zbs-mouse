//! The CLI and the settings window use the same platform input engine.
use anyhow::{Context, Result, bail, ensure};
use std::{
    env, fs,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
use zbs_core::{Action, Binding, COMMON, ConfigFile, Configuration, Control, Mouse};

#[cfg(target_os = "linux")]
#[path = "linux/mod.rs"]
mod platform;
#[cfg(windows)]
#[path = "windows/mod.rs"]
mod platform;
#[cfg(target_os = "macos")]
#[path = "macos/mod.rs"]
mod platform;
#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
#[path = "unsupported.rs"]
mod platform;

#[cfg(feature = "ui")]
mod ui;

#[cfg(any(test, all(feature = "ui", not(target_os = "macos"))))]
mod feed;

#[derive(Debug, Clone, PartialEq, Eq)]
struct DeviceInfo {
    path: String,
    id: String,
    name: String,
    controls: Vec<Control>,
}

struct Session {
    device: DeviceInfo,
    mouse: Mouse,
    profile: Option<String>,
    stop: Arc<AtomicBool>,
}

// Quartz and the Windows mouse hook must never wait on a terminal or pipe.
// A full queue only drops diagnostics, never the original input event.
#[cfg(any(target_os = "macos", windows))]
fn probe_output<T: Send + 'static>(
    stop: Arc<AtomicBool>,
    capture: impl FnOnce(std::sync::mpsc::SyncSender<T>, Arc<AtomicBool>) -> Result<()>,
    write: impl FnOnce(std::sync::mpsc::Receiver<T>) -> std::io::Result<()> + Send + 'static,
) -> Result<()> {
    use std::sync::mpsc;
    let (tx, rx) = mpsc::sync_channel(256);
    let (done, drained) = mpsc::channel();
    let output_stop = stop.clone();
    std::thread::spawn(move || {
        let result = write(rx);
        output_stop.store(true, Ordering::Relaxed);
        let _ = done.send(result);
    });
    capture(tx, stop)?;
    if let Ok(result) = drained.recv_timeout(Duration::from_millis(100)) {
        result?;
    }
    Ok(())
}

const MANUAL_WARNING: &str =
    "Held keys can change a shortcut. Release Ctrl, Alt, Shift and Super before clicking.";

fn automatic_focus() -> bool {
    cfg!(any(windows, target_os = "macos"))
        || (cfg!(target_os = "linux")
            && env::var_os("DISPLAY").is_some()
            && env::var_os("WAYLAND_DISPLAY").is_none()
            && env::var("XDG_SESSION_TYPE").as_deref() != Ok("wayland"))
}

fn validate_windows_profiles(mouse: &Mouse) -> Result<()> {
    let mut names = std::collections::HashSet::new();
    for name in mouse.profiles.keys() {
        ensure!(
            names.insert(zbs_core::folded_name(name)),
            "Duplicate Windows profile {name}. Use a single spelling."
        );
    }
    Ok(())
}

fn validate_platform(config: &Configuration) -> Result<()> {
    if cfg!(windows)
        && let Some(mouse) = config.mice.get("0000:0000")
    {
        validate_windows_profiles(mouse)?;
    }
    Ok(())
}

impl Session {
    fn new(
        device: DeviceInfo,
        config: &Configuration,
        profile: Option<String>,
        stop: Arc<AtomicBool>,
    ) -> Result<Self> {
        let mouse = config
            .mice
            .get(&device.id)
            .context("Choose a mapping in settings or use init first.")?;
        ensure!(mouse.enabled, "This mouse is disabled in settings.");
        if cfg!(windows) {
            validate_windows_profiles(mouse)?;
        }
        let auto = automatic_focus();
        let profile = match profile {
            Some(name) => Some(
                mouse
                    .profile_name(&name, cfg!(windows))
                    .with_context(|| format!("Unknown profile {name}"))?
                    .to_owned(),
            ),
            // No app lookup is necessary when only the common profile exists.
            None if !auto || mouse.profiles.len() == 1 => Some(COMMON.into()),
            None => None,
        };
        #[cfg(target_os = "macos")]
        let supported = platform::engine::has_rules(mouse, &device.controls, profile.as_deref());
        #[cfg(not(target_os = "macos"))]
        let supported = mouse.has_rules_for(&device.controls, profile.as_deref(), auto);
        ensure!(
            supported,
            "Choose a supported action for this mouse and profile before starting."
        );
        Ok(Self {
            device,
            mouse: mouse.clone(),
            profile,
            stop,
        })
    }
}

fn help() -> String {
    let settings = if cfg!(feature = "ui") {
        "    zbs-mouse [ui] [--config PATH]        Open settings\n"
    } else {
        ""
    };
    format!(
        r#"ZBS Mouse
{settings}    zbs-mouse list                         List eligible input devices
    zbs-mouse probe [--device PATH]        Print extra buttons without changing input
    zbs-mouse init [--device PATH]         Add a new profile with Middle → New tab
    zbs-mouse check                        Validate the configuration
    zbs-mouse run [--device PATH]          Remap input until stopped

Options:
    --config PATH     Path to a version 1 JSON file
    --profile APP     Use a fixed app profile instead of detecting focus
    --seconds N       Stop a run or probe after N seconds
    --device PATH     Select the path from list (required for multiple mice)
"#
    )
}

fn default_config() -> Result<PathBuf> {
    #[cfg(windows)]
    let dir = PathBuf::from(env::var_os("APPDATA").context("APPDATA is unset")?);
    #[cfg(target_os = "macos")]
    return platform::config_path();
    #[cfg(not(any(windows, target_os = "macos")))]
    let dir = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")))
        .context("Set HOME or pass --config")?;
    #[cfg(not(target_os = "macos"))]
    Ok(dir.join("zbs-mouse").join("config.json"))
}

fn select_device(path: Option<&str>) -> Result<DeviceInfo> {
    let mut devices = platform::devices()?;
    if let Some(path) = path {
        devices.retain(|d| d.path == path);
    }
    ensure!(
        !devices.is_empty(),
        "No accessible mouse found. Check permissions and run zbs-mouse list."
    );
    ensure!(
        devices.len() == 1,
        "Multiple mice found. Choose one with --device PATH."
    );
    Ok(devices.remove(0))
}

fn main() -> Result<()> {
    let mut args = env::args().skip(1).peekable();
    let command = match args.peek().map(String::as_str) {
        None if !cfg!(feature = "ui") => "help".to_owned(),
        None | Some("--config") => "ui".to_owned(),
        _ => args.next().unwrap(),
    };
    #[cfg(target_os = "macos")]
    if command == "--check-access" {
        let bundle = args.next().context("Provide a bundle identifier")?;
        ensure!(args.next().is_none(), "Specify one application");
        platform::check_access(&bundle);
        return Ok(());
    }
    #[cfg(all(feature = "ui", debug_assertions))]
    if command == "--snapshots" {
        let dir = args.next().context("Provide an output directory")?;
        ensure!(args.next().is_none(), "Specify a single directory");
        return ui::snapshots::capture(PathBuf::from(dir));
    }
    ensure!(
        cfg!(feature = "ui") || command != "ui",
        "Settings are unavailable in the command-line build. Use --help to list commands."
    );
    let mut path = None;
    let mut device = None;
    let mut profile = None;
    let mut seconds = None;
    while let Some(flag) = args.next() {
        let value = args
            .next()
            .with_context(|| format!("Missing value for {flag}"))?;
        ensure!(
            !value.is_empty() && !value.starts_with("--"),
            "Missing value for {flag}"
        );
        match flag.as_str() {
            "--config" if matches!(&*command, "ui" | "init" | "check" | "run") => {
                path = Some(PathBuf::from(value));
            }
            "--device" if matches!(&*command, "init" | "probe" | "run") => device = Some(value),
            "--profile" if command == "run" => profile = Some(value),
            "--seconds" if matches!(&*command, "probe" | "run") => {
                let s = value.parse::<u64>()?;
                ensure!(s > 0, "--seconds must be positive");
                seconds = Some(s);
            }
            _ => bail!("Unexpected option {flag} for {command}"),
        }
    }
    match command.as_str() {
        "--help" | "-h" | "help" => {
            print!("{}", help());
            return Ok(());
        }
        "list" => {
            let all = platform::devices()?;
            for d in &all {
                println!(
                    "{}{}  {}  {}",
                    d.path,
                    if d.id == d.path {
                        String::new()
                    } else {
                        format!("  {}", d.id)
                    },
                    d.name,
                    d.controls
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join(", ")
                );
            }
            ensure!(
                !all.is_empty(),
                "No accessible mouse found. Check input device permissions."
            );
            return Ok(());
        }
        "ui" | "run" | "probe" | "init" | "check" => {}
        _ => bail!("Unknown command {command}\n{}", help()),
    }
    let stop = Arc::new(AtomicBool::new(false));
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    if matches!(command.as_str(), "probe" | "run") {
        platform::handle_signals(&stop)?;
    }
    if let Some(secs) = seconds {
        let stop = Arc::clone(&stop);
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(secs));
            stop.store(true, Ordering::Relaxed);
        });
    }
    if command == "probe" {
        return platform::probe(select_device(device.as_deref())?, stop);
    }
    let path = match path {
        Some(path) => path,
        None => default_config()?,
    };
    match command.as_str() {
        "check" => {
            let cfg = Configuration::parse(
                &fs::read(&path).with_context(|| path.display().to_string())?,
            )?;
            validate_platform(&cfg)?;
            println!(
                "{} valid, {} device profiles",
                path.display(),
                cfg.mice.len()
            );
        }
        "init" => {
            let device = select_device(device.as_deref())?;
            let (mut file, mut config) = ConfigFile::open(&path)?;
            validate_platform(&config)?;
            ensure!(
                !config.mice.contains_key(&device.id),
                "Profile already exists for {}",
                device.id
            );
            ensure!(
                device.controls.contains(&Control::Middle),
                "No middle button reported"
            );
            let mut mouse = Mouse::new(device.name);
            mouse
                .profiles
                .get_mut(COMMON)
                .unwrap()
                .insert("middle".into(), Binding::new(Action::NewTab));
            config.mice.insert(device.id, mouse);
            file.save(&config)?;
            println!(
                "Saved {}. To activate, replace init with run and keep the same options.",
                path.display()
            );
        }
        "run" => {
            let device = select_device(device.as_deref())?;
            let config = Configuration::parse(
                &fs::read(&path).with_context(|| path.display().to_string())?,
            )?;
            if !automatic_focus() {
                eprintln!("Manual profile only. {MANUAL_WARNING}");
            }
            platform::run(Session::new(device, &config, profile, stop)?, || {
                eprintln!("ZBS Mouse active")
            })?;
        }
        #[cfg(all(feature = "ui", windows))]
        "ui" => platform::open_settings(path)?,
        #[cfg(all(feature = "ui", not(windows)))]
        "ui" => ui::open(path)?,
        _ => unreachable!(),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starting_never_creates_a_profile_and_uses_only_the_selected_device() {
        let device = DeviceInfo {
            name: "Test".into(),
            id: "abcd:1234".into(),
            path: "fixture".into(),
            controls: vec![Control::Middle],
        };
        let start = |cfg: &Configuration| {
            Session::new(device.clone(), cfg, None, Arc::new(AtomicBool::new(false)))
        };
        let mut cfg = Configuration::default();
        let mut mouse = Mouse::new("Test");
        mouse
            .profiles
            .get_mut(COMMON)
            .unwrap()
            .insert("middle".into(), Binding::new(Action::Copy));
        cfg.mice.insert("abcd:5678".into(), mouse.clone());
        assert!(start(&cfg).is_err());
        cfg.mice.insert(device.id.clone(), mouse);
        assert_eq!(start(&cfg).unwrap().profile.as_deref(), Some(COMMON));
    }

    #[test]
    fn windows_profile_lookup_reuses_the_original_spelling() {
        let mut mouse = Mouse::new("All Windows mice");
        mouse
            .profiles
            .insert("Firefox.exe".into(), Default::default());
        assert_eq!(mouse.profile_name("firefox.EXE", true), Some("Firefox.exe"));
        assert_eq!(mouse.profile_name("firefox.EXE", false), None);
        assert!(validate_windows_profiles(&mouse).is_ok());
        mouse
            .profiles
            .insert("firefox.exe".into(), Default::default());
        assert!(validate_windows_profiles(&mouse).is_err());

        let mut mouse = Mouse::new("All Windows mice");
        mouse.profiles.insert("Café.exe".into(), Default::default());
        let alternate = "CAFE\u{301}.EXE";
        assert_eq!(mouse.profile_name(alternate, true), Some("Café.exe"));
        mouse.profiles.insert(alternate.into(), Default::default());
        assert!(validate_windows_profiles(&mouse).is_err());
    }
}
