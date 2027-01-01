//! Windows and Linux activate one explicit session. Stop and join the worker
//! before editing again or closing the last window.
use super::*;
use crate::feed;
use serde::{Deserialize, Serialize};
use std::{
    io::Write,
    process::Command,
    sync::mpsc,
    thread,
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Default, Deserialize, Serialize)]
#[serde(default)]
struct Preferences {
    language: String,
    automatic: bool,
    checked_at: u64,
}

struct Worker {
    stop: Arc<AtomicBool>,
    thread: thread::JoinHandle<Result<()>>,
    ready: mpsc::Receiver<()>,
}

pub(super) struct Runtime {
    worker: Option<Worker>,
    prefs: Preferences,
    update: Option<mpsc::Receiver<Result<[u32; 3]>>>,
    release: Option<[u32; 3]>,
    poll_at: Instant,
    #[cfg(windows)]
    first_frame: bool,
}

impl Runtime {
    pub(super) fn new() -> Result<Self> {
        Ok(Self {
            worker: None,
            prefs: Preferences::default(),
            update: None,
            release: None,
            poll_at: Instant::now(),
            #[cfg(windows)]
            first_frame: true,
        })
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn build_version() -> Option<[u32; 3]> {
    let tag = env!("ZBS_RELEASE_TAG").strip_prefix('v')?;
    feed::version(tag.split('-').next()?)
}

fn latest() -> Result<[u32; 3]> {
    #[cfg(windows)]
    let mut command = {
        use std::os::windows::process::CommandExt;
        let windows = PathBuf::from(env::var_os("SystemRoot").context("Missing SystemRoot")?);
        let mut curl = Command::new(windows.join("System32/curl.exe"));
        curl.creation_flags(0x08000000); // CREATE_NO_WINDOW
        curl
    };
    #[cfg(not(windows))]
    let mut command = Command::new("/usr/bin/curl");
    // Disable curlrc, restrict protocols and limit both execution time and
    // response size. Never execute a downloaded file or open a feed-provided URL.
    let data = command
        .args([
            "--disable",
            "--proto",
            "=https",
            "--fail",
            "--silent",
            "--max-time",
            "15",
            "--max-filesize",
            "1048576",
            feed::URL,
        ])
        .output()
        .context("Cannot start curl")?;
    ensure!(
        data.status.success() && data.stdout.len() <= 1_048_576,
        "Update failed"
    );
    feed::verify(&data.stdout)
}

impl Editor {
    fn prefs_path(&self) -> PathBuf {
        self.path.with_added_extension("preferences.json")
    }

    pub(super) fn language(&mut self) -> String {
        if let Ok(data) = fs::read(self.prefs_path())
            && let Ok(prefs) = serde_json::from_slice(&data)
        {
            self.runtime.prefs = prefs;
        }
        self.runtime.prefs.language.clone()
    }

    fn save_preferences(&self) -> Result<()> {
        let path = self.prefs_path();
        let dir = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| std::path::Path::new("."));
        fs::create_dir_all(dir)?;
        let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
        tmp.write_all(&serde_json::to_vec_pretty(&self.runtime.prefs)?)?;
        tmp.persist(path)?;
        Ok(())
    }

    pub(super) fn persist_language(&mut self, name: &str) -> Result<()> {
        self.runtime.prefs.language = name.into();
        self.save_preferences()
    }

    pub(super) fn update_preferences(&self, v: &View) {
        v.set_version(if build_version().is_some() {
            env!("ZBS_RELEASE_TAG").into()
        } else {
            labels::text(v.get_locale(), "Local build").into()
        });
        v.set_updates(build_version().is_some());
        v.set_automatic(self.runtime.prefs.automatic);
    }

    pub(super) fn start(&mut self, ui: &Settings) -> Result<()> {
        self.refresh(&ui.global::<View>())
    }

    pub(super) fn refresh(&mut self, v: &View) -> Result<()> {
        ensure!(self.runtime.worker.is_none(), "Stop to edit mappings.");
        let devices = platform::devices()?;
        if !v.get_dirty() {
            status(
                v,
                if devices.is_empty() {
                    ""
                } else {
                    "Choose a mapping and press Start"
                },
            );
        }
        self.set_devices(v, devices);
        Ok(())
    }

    pub(super) fn platform_details(&self, v: &View, d: &DeviceInfo, _mouse: &Mouse) {
        let hint = if cfg!(windows) {
            labels::text(v.get_locale(), "One profile applies to every Windows mouse").to_owned()
        } else {
            format!("{} · {}", d.id, d.path)
        };
        v.set_device_hint(hint.into());
    }

    pub(super) fn toggle(&mut self, v: &View) -> Result<()> {
        if let Some(worker) = &self.runtime.worker {
            worker.stop.store(true, Ordering::Relaxed);
            status(v, "Stopping…");
            return Ok(());
        }
        let device = self.device().context("Choose a mouse")?.clone();
        let profile = (v.get_fixed_profile() || !v.get_auto_focus()).then(|| self.profile.clone());
        let stop = Arc::new(AtomicBool::new(false));
        let session = Session::new(device, &self.config, profile, stop.clone())?;
        if v.get_dirty() {
            self.save(v)?;
        }
        let (tx, ready) = mpsc::channel();
        let thread = thread::spawn(move || {
            platform::run(session, || {
                let _ = tx.send(());
            })
        });
        self.runtime.worker = Some(Worker {
            stop,
            thread,
            ready,
        });
        status(v, "Starting…");
        v.set_active(true);
        Ok(())
    }

    pub(super) fn shutdown(&mut self) {
        if let Some(worker) = self.runtime.worker.take() {
            worker.stop.store(true, Ordering::Relaxed);
            let _ = worker.thread.join();
        }
    }

    pub(super) fn poll(&mut self, _window: &Settings, v: &View) -> Result<()> {
        #[cfg(windows)]
        if self.runtime.first_frame && _window.window().size().width > 0 {
            self.runtime.first_frame = false;
            platform::fit_window(_window.window());
        }
        if let Some(worker) = self.runtime.worker.as_ref() {
            if worker.ready.try_recv().is_ok() {
                status(v, "Active · Stop to edit mappings");
            }
            if worker.thread.is_finished() {
                v.set_active(false);
                let result = self.runtime.worker.take().unwrap().thread.join();
                result.map_err(|_| anyhow::anyhow!("Input worker failed"))??;
                status(v, "Stopped");
            }
        }
        if let Some(rx) = &self.runtime.update {
            match rx.try_recv() {
                Err(mpsc::TryRecvError::Empty) => return Ok(()),
                result => {
                    self.runtime.update = None;
                    v.set_checking(false);
                    let message = match result {
                        Ok(Ok(next))
                            if build_version().is_some_and(|current| {
                                next > current
                                    || (next == current && env!("ZBS_RELEASE_TAG").contains('-'))
                            }) =>
                        {
                            self.runtime.release = Some(next);
                            v.set_update_available(true);
                            format!(
                                "{} · {}.{}.{}",
                                labels::text(v.get_locale(), "Update available"),
                                next[0],
                                next[1],
                                next[2]
                            )
                        }
                        Ok(Ok(_)) => labels::text(v.get_locale(), "No updates available").into(),
                        _ => labels::text(v.get_locale(), "Update failed").into(),
                    };
                    v.set_update_status(message.into());
                }
            }
        }
        if Instant::now() >= self.runtime.poll_at {
            self.runtime.poll_at = Instant::now() + Duration::from_secs(60);
            if v.get_updates()
                && v.get_automatic()
                && !v.get_update_available()
                && now().saturating_sub(self.runtime.prefs.checked_at) >= 86400
            {
                self.check(v)?;
            }
        }
        Ok(())
    }

    pub(super) fn show_file(&self) -> Result<()> {
        let path = self.path.canonicalize()?;
        let dir = path.parent().context("No configuration directory")?;
        #[cfg(windows)]
        let mut command = Command::new(
            PathBuf::from(env::var_os("SystemRoot").context("Missing SystemRoot")?)
                .join("explorer.exe"),
        );
        #[cfg(not(windows))]
        let mut command = Command::new("xdg-open");
        command.arg(dir).spawn()?;
        Ok(())
    }

    pub(super) fn automatic(&mut self, v: &View) -> Result<()> {
        let automatic = !v.get_automatic();
        self.runtime.prefs.automatic = automatic;
        self.save_preferences()?;
        v.set_automatic(automatic);
        self.runtime.poll_at = Instant::now();
        Ok(())
    }

    pub(super) fn check(&mut self, v: &View) -> Result<()> {
        if !v.get_updates() || self.runtime.update.is_some() {
            return Ok(());
        }
        if let Some([a, b, c]) = self.runtime.release {
            webbrowser::open(&format!(
                "https://github.com/romansalin/zbs-mouse/releases/tag/v{a}.{b}.{c}"
            ))?;
            return Ok(());
        }
        if v.get_automatic() {
            self.runtime.prefs.checked_at = now();
            self.save_preferences()?;
        }
        let (tx, rx) = mpsc::channel();
        self.runtime.update = Some(rx);
        v.set_checking(true);
        v.set_update_status(labels::text(v.get_locale(), "Checking for updates…").into());
        thread::spawn(move || {
            let _ = tx.send(latest());
        });
        Ok(())
    }
}
