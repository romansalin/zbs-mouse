use crate::{Action, Binding, Control, Modifier, Shortcut};
use serde::{Deserialize, Deserializer, Serialize, de};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;
use unicode_general_category::{GeneralCategory, get_general_category};
use unicode_normalization::UnicodeNormalization;

pub const COMMON: &str = "*";
pub type Profile = BTreeMap<String, Binding>;

// Swift dictionaries compare Unicode strings by canonical equivalence.
// Keep the spelling in the file while recognizing both forms of a name.
fn equivalent(a: &str, b: &str) -> bool {
    a == b || ((!a.is_ascii() || !b.is_ascii()) && a.nfc().eq(b.nfc()))
}

fn lookup<'a, V>(map: &'a BTreeMap<String, V>, key: &str) -> Option<&'a V> {
    map.get(key).or_else(|| {
        map.iter()
            .find_map(|(name, value)| equivalent(name, key).then_some(value))
    })
}

/// Windows compares executable names without regard to case. Normalize after
/// lowercasing as well, since case conversion can introduce combining marks.
pub fn folded_name(name: &str) -> String {
    name.to_lowercase().nfc().collect()
}

fn distinct_names<V>(map: &BTreeMap<String, V>) -> bool {
    if map.keys().all(|key| key.is_ascii()) {
        return true;
    }
    let mut seen = BTreeSet::new();
    map.keys()
        .all(|name| seen.insert(name.nfc().collect::<String>()))
}

// Derived structs already reject duplicate fields. By default a BTreeMap
// would silently keep the last entry and destroy the first on the next save.
fn unique_map<'de, D: Deserializer<'de>, V: Deserialize<'de>>(
    deserializer: D,
) -> Result<BTreeMap<String, V>, D::Error> {
    struct Unique<V>(std::marker::PhantomData<V>);
    impl<'de, V: Deserialize<'de>> de::Visitor<'de> for Unique<V> {
        type Value = BTreeMap<String, V>;

        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("an object with unique keys")
        }

        fn visit_map<A: de::MapAccess<'de>>(self, mut input: A) -> Result<Self::Value, A::Error> {
            let mut entries = BTreeMap::new();
            while let Some(key) = input.next_key::<String>()? {
                if entries.contains_key(&key) {
                    return Err(de::Error::custom(format!("duplicate key {key:?}")));
                }
                entries.insert(key, input.next_value()?);
            }
            Ok(entries)
        }
    }
    deserializer.deserialize_map(Unique(std::marker::PhantomData))
}

fn unique_nested_map<'de, D: Deserializer<'de>, V: Deserialize<'de>>(
    deserializer: D,
) -> Result<BTreeMap<String, BTreeMap<String, V>>, D::Error> {
    #[derive(Deserialize)]
    #[serde(transparent, bound(deserialize = "T: Deserialize<'de>"))]
    struct Inner<T>(#[serde(deserialize_with = "unique_map")] BTreeMap<String, T>);

    Ok(unique_map::<_, Inner<V>>(deserializer)?
        .into_iter()
        .map(|(key, Inner(values))| (key, values))
        .collect())
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Mouse {
    pub name: String,
    pub enabled: bool,
    pub reverse_tilt: bool,
    #[serde(deserialize_with = "unique_nested_map")]
    pub profiles: BTreeMap<String, Profile>,
    #[serde(
        default,
        deserialize_with = "unique_nested_map",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    pub named_shortcuts: BTreeMap<String, BTreeMap<String, Shortcut>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub learned_controls: Vec<String>,
    #[serde(
        default,
        deserialize_with = "unique_map",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    pub control_names: BTreeMap<String, String>,
}

impl Mouse {
    /// Return the stored spelling for edits so a user never gets a second,
    /// canonically equivalent application entry.
    pub fn profile_name(&self, app: &str, ignore_case: bool) -> Option<&str> {
        if let Some((name, _)) = self.profiles.get_key_value(app) {
            return Some(name);
        }
        let found = if ignore_case {
            let key = folded_name(app);
            self.profiles.keys().find(|name| folded_name(name) == key)
        } else {
            self.profiles.keys().find(|name| equivalent(name, app))
        };
        found.map(String::as_str)
    }

    pub fn remove_profile(&mut self, app: &str) {
        if app != COMMON {
            self.profiles.retain(|name, _| !equivalent(name, app));
            self.named_shortcuts
                .retain(|name, _| !equivalent(name, app));
        }
    }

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
        let app = self.profile_name(app, false).unwrap_or(COMMON);
        self.resolve(app, &control.slot(modifier))
    }

    fn resolve(&self, app: &str, slot: &str) -> Option<Binding> {
        let (owner, rule) = [app, COMMON]
            .into_iter()
            .find_map(|id| self.profiles.get(id)?.get(slot).map(|b| (id, b)))?;
        if let Some(name) = &rule.shortcut_name {
            return lookup(lookup(&self.named_shortcuts, owner)?, name)
                .cloned()
                .map(Binding::custom);
        }
        Some(rule.clone())
    }

    /// Build the effective rules once when a native editor or the foreground
    /// application changes. Disabled mice can still preview their saved rules.
    pub fn resolved_profile(&self, app: &str) -> Profile {
        let app = self.profile_name(app, false).unwrap_or(COMMON);
        let mut result = Profile::new();
        for owner in [COMMON, app] {
            if let Some(entries) = self.profiles.get(owner) {
                for slot in entries.keys() {
                    if let Some(rule) = self.resolve(app, slot)
                        && rule.action != Action::Passthrough
                    {
                        result.insert(slot.clone(), rule);
                    }
                }
            }
            if app == COMMON {
                break;
            }
        }
        result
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
                fixed.is_none_or(|selected| equivalent(selected, app))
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
    #[serde(deserialize_with = "unique_map")]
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

#[derive(Debug)]
pub enum ConfigError {
    Format(String),
    Version(u32),
    Mouse(String),
    Control(String),
    Binding(String),
    Shortcut(String),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::Format(message) => f.write_str(message),
            Self::Version(version) => write!(f, "Unsupported configuration version {version}"),
            Self::Mouse(id) => write!(f, "Invalid device or application on {id}"),
            Self::Control(id) => write!(f, "Invalid control on {id}"),
            Self::Binding(location) => write!(f, "Invalid rule {location}"),
            Self::Shortcut(location) => write!(f, "Invalid shortcut {location}"),
        }
    }
}

impl std::error::Error for ConfigError {}

impl From<serde_json::Error> for ConfigError {
    fn from(error: serde_json::Error) -> Self {
        Self::Format(error.to_string())
    }
}

pub fn valid_name(s: &str) -> bool {
    !s.is_empty()
        && s.trim() == s
        && !s.chars().any(|c| {
            matches!(
                get_general_category(c),
                GeneralCategory::Control | GeneralCategory::Format
            )
        })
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
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.version != 1 {
            return Err(ConfigError::Version(self.version));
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
                || !distinct_names(&m.profiles)
                || !distinct_names(&m.named_shortcuts)
            {
                return Err(ConfigError::Mouse(id.clone()));
            }
            if m.control_names
                .iter()
                .any(|(k, v)| k.parse::<Control>().is_err() || !valid_name(v))
                || m.learned_controls
                    .iter()
                    .any(|k| k.parse::<Control>().is_err())
            {
                return Err(ConfigError::Control(id.clone()));
            }
            for (app, entries) in &m.named_shortcuts {
                if lookup(&m.profiles, app).is_none() {
                    return Err(ConfigError::Mouse(id.clone()));
                }
                if !distinct_names(entries) {
                    return Err(ConfigError::Binding(format!("{id} / {app}")));
                }
                for (name, shortcut) in entries {
                    if !valid_name(name) {
                        return Err(ConfigError::Binding(format!("{id} / {app} / {name}")));
                    }
                    if !shortcut.valid() {
                        return Err(ConfigError::Shortcut(format!("{id} / {app} / {name}")));
                    }
                }
            }
            for (app, profile) in &m.profiles {
                if !valid_name(app) {
                    return Err(ConfigError::Mouse(id.clone()));
                }
                for (slot, rule) in profile {
                    let location = || format!("{id} / {app} / {slot}");
                    if !valid_slot(slot) {
                        return Err(ConfigError::Binding(location()));
                    }
                    if let Some(name) = &rule.shortcut_name {
                        if rule.action != Action::Custom
                            || rule.shortcut.is_some()
                            || lookup(&m.named_shortcuts, app)
                                .and_then(|list| lookup(list, name))
                                .is_none()
                        {
                            return Err(ConfigError::Binding(location()));
                        }
                    } else if (rule.action == Action::Custom) != rule.shortcut.is_some()
                        || rule.shortcut.as_ref().is_some_and(|s| !s.valid())
                    {
                        return Err(ConfigError::Shortcut(location()));
                    }
                }
            }
        }
        Ok(())
    }

    pub fn parse(data: &[u8]) -> Result<Self, ConfigError> {
        let mut raw: serde_json::Value = serde_json::from_slice(data)?;
        // A newer format may contain fields the version 1 decoder cannot read.
        if let Some(version) = raw.get("version").and_then(|v| v.as_u64())
            && let Ok(version) = u32::try_from(version)
            && version != 1
        {
            return Err(ConfigError::Version(version));
        }
        // Decode directly from bytes so duplicate keys cannot disappear.
        let result: Self = serde_json::from_slice(data)?;
        result.validate()?;
        // Serde also accepts positional arrays for structs and tagged objects
        // for simple enums. Version 1 requires named fields and string enums.
        if let Some(mice) = raw.get_mut("mice").and_then(|v| v.as_object_mut()) {
            for mouse in mice.values_mut().filter_map(|v| v.as_object_mut()) {
                // Empty optional collections are omitted by the Rust writer.
                for field in ["namedShortcuts", "controlNames", "learnedControls"] {
                    if mouse.get(field).is_some_and(|v| {
                        v.as_array().is_some_and(Vec::is_empty)
                            || v.as_object().is_some_and(serde_json::Map::is_empty)
                    }) {
                        mouse.remove(field);
                    }
                }
            }
        }
        if raw != serde_json::to_value(&result)? {
            return Err(ConfigError::Format(
                "Unsupported configuration structure".into(),
            ));
        }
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
            .transpose()
            .map_err(io::Error::other)?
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
