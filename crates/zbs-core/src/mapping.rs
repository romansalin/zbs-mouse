use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Control {
    Middle,
    Back,
    Forward,
    Extra(u8),
    TiltLeft,
    TiltRight,
}

impl Control {
    /// The display order is the same for declared and learned controls.
    pub fn all() -> impl Iterator<Item = Self> {
        [Self::TiltLeft, Self::TiltRight]
            .into_iter()
            .chain((3..=32).filter_map(Self::button))
    }

    /// Button numbers are one-based and follow the saved macOS profiles.
    pub fn button(number: u8) -> Option<Self> {
        match number {
            3 => Some(Self::Middle),
            4 => Some(Self::Back),
            5 => Some(Self::Forward),
            6..=32 => Some(Self::Extra(number)),
            _ => None,
        }
    }

    pub fn tilt(right: bool, reversed: bool) -> Self {
        if right ^ reversed {
            Self::TiltRight
        } else {
            Self::TiltLeft
        }
    }

    pub fn slot(self, modifier: Option<Modifier>) -> String {
        match modifier {
            Some(m) => format!("{}+{self}", m.name()),
            None => self.to_string(),
        }
    }
}

impl fmt::Display for Control {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Middle => "middle",
            Self::Back => "back",
            Self::Forward => "forward",
            Self::Extra(n) => return write!(f, "button{n}"),
            Self::TiltLeft => "tiltLeft",
            Self::TiltRight => "tiltRight",
        })
    }
}

impl FromStr for Control {
    type Err = &'static str;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "middle" => Ok(Self::Middle),
            "back" => Ok(Self::Back),
            "forward" => Ok(Self::Forward),
            "tiltLeft" => Ok(Self::TiltLeft),
            "tiltRight" => Ok(Self::TiltRight),
            _ => s
                .strip_prefix("button")
                .and_then(|n| n.parse().ok())
                .and_then(Self::button)
                .filter(|c| c.to_string() == s)
                .ok_or("unknown button"),
        }
    }
}

// Preserve the JSON names. On Linux and Windows, Option is Alt and Command is Super/Win.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Modifier {
    Control,
    Shift,
    Option,
    Command,
}

impl Modifier {
    pub const ALL: [Self; 4] = [Self::Control, Self::Shift, Self::Option, Self::Command];
    pub fn name(self) -> &'static str {
        match self {
            Self::Control => "control",
            Self::Shift => "shift",
            Self::Option => "option",
            Self::Command => "command",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Shortcut {
    pub key: String,
    pub modifiers: Vec<Modifier>,
}

impl Shortcut {
    pub fn new(key: &str, modifiers: &[Modifier]) -> Self {
        Self {
            key: key.to_owned(),
            modifiers: modifiers.to_vec(),
        }
    }

    /// Physical key tokens shared by validation, the picker and platform adapters.
    pub const KEYS: &[&str] = &[
        "A",
        "B",
        "C",
        "D",
        "E",
        "F",
        "G",
        "H",
        "I",
        "J",
        "K",
        "L",
        "M",
        "N",
        "O",
        "P",
        "Q",
        "R",
        "S",
        "T",
        "U",
        "V",
        "W",
        "X",
        "Y",
        "Z",
        "0",
        "1",
        "2",
        "3",
        "4",
        "5",
        "6",
        "7",
        "8",
        "9",
        "-",
        "=",
        "[",
        "]",
        "\\",
        ";",
        "'",
        ",",
        ".",
        "/",
        "`",
        "Return",
        "Tab",
        "Space",
        "Delete",
        "Esc",
        "Home",
        "End",
        "Page Up",
        "Page Down",
        "←",
        "→",
        "↑",
        "↓",
        "F1",
        "F2",
        "F3",
        "F4",
        "F5",
        "F6",
        "F7",
        "F8",
        "F9",
        "F10",
        "F11",
        "F12",
    ];

    pub fn valid(&self) -> bool {
        Self::KEYS.contains(&self.key.as_str())
            && self.modifiers.len() <= 4
            && self
                .modifiers
                .iter()
                .enumerate()
                .all(|(i, m)| !self.modifiers[..i].contains(m))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Action {
    Passthrough,
    Disabled,
    Custom,
    PreviousTab,
    NextTab,
    NewTab,
    CloseTab,
    ReopenTab,
    Back,
    Forward,
    Reload,
    Address,
    ZoomIn,
    ZoomOut,
    ResetZoom,
    PreviousPane,
    NextPane,
    SplitVertical,
    SplitHorizontal,
    Copy,
    Paste,
    Cut,
    Undo,
    Redo,
    SelectAll,
    Find,
    NewWindow,
    Minimize,
    Fullscreen,
    Hide,
}

impl Action {
    /// Common desktop shortcuts. App-specific macOS actions stay readable but
    /// fall through until the platform has a meaningful equivalent.
    pub fn shortcut(self) -> Option<Shortcut> {
        use Modifier::{Control as Ctrl, Option as Alt, Shift};
        let (key, mods): (&str, &[Modifier]) = match self {
            Self::PreviousTab => ("Tab", &[Ctrl, Shift]),
            Self::NextTab => ("Tab", &[Ctrl]),
            Self::NewTab => ("T", &[Ctrl]),
            Self::CloseTab => ("W", &[Ctrl]),
            Self::ReopenTab => ("T", &[Ctrl, Shift]),
            Self::Back => ("←", &[Alt]),
            Self::Forward => ("→", &[Alt]),
            Self::Reload => ("R", &[Ctrl]),
            Self::Address => ("L", &[Ctrl]),
            Self::ZoomIn => ("=", &[Ctrl]),
            Self::ZoomOut => ("-", &[Ctrl]),
            Self::ResetZoom => ("0", &[Ctrl]),
            Self::Copy => ("C", &[Ctrl]),
            Self::Paste => ("V", &[Ctrl]),
            Self::Cut => ("X", &[Ctrl]),
            Self::Undo => ("Z", &[Ctrl]),
            Self::Redo => ("Z", &[Ctrl, Shift]),
            Self::SelectAll => ("A", &[Ctrl]),
            Self::Find => ("F", &[Ctrl]),
            Self::NewWindow => ("N", &[Ctrl]),
            Self::Fullscreen => ("F11", &[]),
            Self::Passthrough
            | Self::Disabled
            | Self::Custom
            | Self::PreviousPane
            | Self::NextPane
            | Self::SplitVertical
            | Self::SplitHorizontal
            | Self::Minimize
            | Self::Hide => return None,
        };
        Some(Shortcut::new(key, mods))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Binding {
    pub action: Action,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shortcut: Option<Shortcut>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shortcut_name: Option<String>,
}

impl Binding {
    pub fn resolved(&self) -> Option<Shortcut> {
        if self.action == Action::Custom {
            self.shortcut.clone()
        } else {
            self.action.shortcut()
        }
    }

    /// A physical modifier stays down while the synthetic shortcut runs.
    /// Never change the user's modifier state or silently send a different chord.
    pub fn supports_layer(&self, layer: Option<Modifier>) -> bool {
        match layer {
            None => true,
            Some(m) => self.resolved().is_none_or(|s| s.modifiers.contains(&m)),
        }
    }

    pub fn new(action: Action) -> Self {
        Self {
            action,
            shortcut: None,
            shortcut_name: None,
        }
    }
    pub fn custom(shortcut: Shortcut) -> Self {
        Self {
            shortcut: Some(shortcut),
            ..Self::new(Action::Custom)
        }
    }

    pub fn named(name: impl Into<String>) -> Self {
        Self {
            shortcut_name: Some(name.into()),
            ..Self::new(Action::Custom)
        }
    }
}
