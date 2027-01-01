use crate::{Action, Binding, Control, Modifier, Shortcut};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

pub const COMMON: &str = "*";
pub type Profile = BTreeMap<String, Binding>;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Mouse {
    pub name: String,
    pub enabled: bool,
    pub reverse_tilt: bool,
    pub profiles: BTreeMap<String, Profile>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub named_shortcuts: BTreeMap<String, BTreeMap<String, Shortcut>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub learned_controls: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub control_names: BTreeMap<String, String>,
}

impl Mouse {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            enabled: true,
            reverse_tilt: false,
            profiles: BTreeMap::from([(COMMON.into(), Profile::new())]),
            named_shortcuts: BTreeMap::new(),
            learned_controls: Vec::new(),
            control_names: BTreeMap::new(),
        }
    }

    /// Inherited named shortcuts must resolve against the profile that declared the rule.
    pub fn binding(
        &self,
        app: &str,
        control: Control,
        modifier: Option<Modifier>,
    ) -> Option<Binding> {
        if !self.enabled {
            return None;
        }
        let slot = control.slot(modifier);
        let (owner, rule) = [app, COMMON]
            .into_iter()
            .find_map(|id| self.profiles.get(id)?.get(&slot).map(|b| (id, b)))?;
        if let Some(name) = &rule.shortcut_name {
            return self
                .named_shortcuts
                .get(owner)?
                .get(name)
                .cloned()
                .map(Binding::custom);
        }
        Some(rule.clone())
    }

    /// Check what this device and session can actually deliver, including
    /// inherited rules and explicit pass-through overrides.
    pub fn has_rules_for(
        &self,
        controls: &[Control],
        fixed: Option<&str>,
        modifiers: bool,
    ) -> bool {
        self.enabled
            && self.profiles.keys().any(|app| {
                fixed.is_none_or(|selected| selected == app)
                    && controls.iter().any(|&control| {
                        let layers = Modifier::ALL.into_iter().filter(|_| modifiers).map(Some);
                        std::iter::once(None).chain(layers).any(|layer| {
                            self.binding(app, control, layer).is_some_and(|b| {
                                b.action == Action::Disabled
                                    || (b.resolved().is_some() && b.supports_layer(layer))
                            })
                        })
                    })
            })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Configuration {
    pub version: u32,
    pub mice: BTreeMap<String, Mouse>,
}

impl Default for Configuration {
    fn default() -> Self {
        Self {
            version: 1,
            mice: BTreeMap::new(),
        }
    }
}

fn valid_name(s: &str) -> bool {
    !s.is_empty() && s.trim() == s && !s.chars().any(char::is_control)
}
fn valid_slot(s: &str) -> bool {
    let key = match s.split_once('+') {
        None => s,
        Some((name, key)) if Modifier::ALL.iter().any(|m| m.name() == name) => key,
        Some(_) => return false,
    };
    key.parse::<Control>().is_ok()
}

impl Configuration {
    pub fn validate(&self) -> Result<(), String> {
        if self.version != 1 {
            return Err(format!(
                "Unsupported configuration version {}",
                self.version
            ));
        }
        for (id, m) in &self.mice {
            if id.len() != 9
                || id.as_bytes()[4] != b':'
                || !id
                    .bytes()
                    .enumerate()
                    .all(|(i, c)| i == 4 || c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
                || m.name.is_empty()
                || !m.profiles.contains_key(COMMON)
            {
                return Err(format!("Invalid device or missing common profile for {id}"));
            }
            if m.control_names
                .iter()
                .any(|(k, v)| k.parse::<Control>().is_err() || !valid_name(v))
                || m.learned_controls
                    .iter()
                    .any(|k| k.parse::<Control>().is_err())
            {
                return Err(format!("Invalid control on {id}"));
            }
            for (app, entries) in &m.named_shortcuts {
                if !m.profiles.contains_key(app)
                    || entries.iter().any(|(n, s)| !valid_name(n) || !s.valid())
                {
                    return Err(format!("Invalid named shortcuts for {app} on {id}"));
                }
            }
            for (app, profile) in &m.profiles {
                if !valid_name(app) {
                    return Err(format!("Invalid application on {id}"));
                }
                for (slot, rule) in profile {
                    let valid = match (&rule.shortcut, &rule.shortcut_name) {
                        (None, None) => rule.action != Action::Custom,
                        (Some(s), None) => rule.action == Action::Custom && s.valid(),
                        (None, Some(name)) => {
                            rule.action == Action::Custom
                                && m.named_shortcuts
                                    .get(app)
                                    .is_some_and(|list| list.contains_key(name))
                        }
                        _ => false,
                    };
                    if !valid_slot(slot) || !valid {
                        return Err(format!("Invalid rule {id} / {app} / {slot}"));
                    }
                }
            }
        }
        Ok(())
    }

    pub fn parse(data: &[u8]) -> io::Result<Self> {
        let result: Self = serde_json::from_slice(data).map_err(io::Error::other)?;
        result.validate().map_err(io::Error::other)?;
        Ok(result)
    }
}

/// Refuse to overwrite edits from another process. Resolve an existing
/// symlink before creating the temporary file on the same filesystem.
pub struct ConfigFile {
    path: PathBuf,
    original: Option<Vec<u8>>,
}

fn read_existing(path: &Path) -> io::Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == io::ErrorKind::NotFound && !path.is_symlink() => Ok(None),
        Err(e) => Err(e),
    }
}

impl ConfigFile {
    pub fn open(path: impl Into<PathBuf>) -> io::Result<(Self, Configuration)> {
        let path = path.into();
        let original = read_existing(&path)?;
        let config = original
            .as_deref()
            .map(Configuration::parse)
            .transpose()?
            .unwrap_or_default();
        Ok((Self { path, original }, config))
    }

    pub fn save(&mut self, config: &Configuration) -> io::Result<()> {
        config.validate().map_err(io::Error::other)?;
        let mut data = serde_json::to_vec_pretty(config)?;
        data.push(b'\n');
        let dest = if self.path.is_symlink() {
            self.path.canonicalize()?
        } else {
            self.path.clone()
        };
        let parent = dest
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        fs::create_dir_all(parent)?;
        let mut tmp = NamedTempFile::new_in(parent)?;
        tmp.write_all(&data)?;
        tmp.as_file().sync_all()?;
        // Lock a stable sidecar, since replacing the file also replaces its
        // inode. Other editors are covered by the content check below.
        let lock = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(dest.with_added_extension("lock"))?;
        lock.try_lock().map_err(|err| match err {
            fs::TryLockError::WouldBlock => {
                io::Error::other("Another ZBS Mouse instance is saving. Try again.")
            }
            fs::TryLockError::Error(e) => e,
        })?;
        if read_existing(&self.path)? != self.original {
            return Err(io::Error::other(
                "Configuration changed on disk. Reload before saving.",
            ));
        }
        if self.original.is_none() {
            tmp.persist_noclobber(dest)?;
        } else {
            tmp.persist(dest)?;
        }
        self.original = Some(data);
        Ok(())
    }
}
