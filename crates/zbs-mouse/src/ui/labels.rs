//! Keep the four UI catalogs in the bundle and embed them in standalone binaries.
use std::{collections::HashMap, sync::LazyLock};
use zbs_core::{Control, Modifier, Shortcut};

pub const LANGUAGES: [&str; 5] = ["auto", "en", "ru", "zh-Hans", "zh-Hant"];
type Catalog = HashMap<&'static str, &'static str>;
static CATALOGS: LazyLock<[Catalog; 4]> = LazyLock::new(|| {
    [
        include_str!("../../../../Resources/en.lproj/Localizable.strings"),
        include_str!("../../../../Resources/ru.lproj/Localizable.strings"),
        include_str!("../../../../Resources/zh-Hans.lproj/Localizable.strings"),
        include_str!("../../../../Resources/zh-Hant.lproj/Localizable.strings"),
    ]
    .map(|source| {
        source
            .lines()
            .filter(|s| !s.is_empty())
            .map(|s| {
                s.strip_prefix('"')
                    .and_then(|s| s.strip_suffix("\";"))
                    .and_then(|s| s.split_once("\" = \""))
                    .expect("Expected a quoted key and value")
            })
            .collect()
    })
});

fn system() -> String {
    #[cfg(target_os = "macos")]
    return crate::platform::preferences::system_language();
    #[cfg(windows)]
    {
        let mut text = [0u16; 85];
        // SAFETY: the system function receives the capacity of the UTF-16 buffer.
        let len = unsafe {
            windows_sys::Win32::Globalization::GetUserDefaultLocaleName(
                text.as_mut_ptr(),
                text.len() as i32,
            )
        };
        if len > 1 {
            return String::from_utf16_lossy(&text[..len as usize - 1]);
        }
        "en".into()
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .filter_map(|name| std::env::var(name).ok())
        .find(|s| !s.is_empty())
        .unwrap_or_default()
}

pub fn resolve(index: i32) -> i32 {
    if (1..=4).contains(&index) {
        return index;
    }
    let locale = system().replace('_', "-").to_ascii_lowercase();
    if locale.starts_with("ru") {
        return 2;
    }
    if locale.starts_with("zh") {
        if ["hant", "-tw", "-hk", "-mo"]
            .iter()
            .any(|s| locale.contains(s))
        {
            return 4;
        }
        return 3;
    }
    1
}

pub fn text(index: i32, key: &str) -> &str {
    CATALOGS[(index.clamp(1, 4) - 1) as usize]
        .get(key)
        .copied()
        .unwrap_or(key)
}

pub fn control(index: i32, c: Control) -> String {
    match c {
        Control::TiltLeft => text(index, "Tilt left").into(),
        Control::TiltRight => text(index, "Tilt right").into(),
        Control::Middle => text(index, "Middle click").into(),
        _ => {
            let n = match c {
                Control::Back => 4,
                Control::Forward => 5,
                Control::Extra(n) => n,
                _ => unreachable!(),
            };
            text(index, "Button %@").replace("%@", &n.to_string())
        }
    }
}

pub const MODS: [Modifier; 4] = [
    Modifier::Control,
    Modifier::Option,
    Modifier::Shift,
    Modifier::Command,
];

pub fn symbol(m: Modifier) -> &'static str {
    match m {
        Modifier::Control => {
            if cfg!(target_os = "macos") {
                "⌃"
            } else {
                "Ctrl"
            }
        }
        Modifier::Option => {
            if cfg!(target_os = "macos") {
                "⌥"
            } else {
                "Alt"
            }
        }
        Modifier::Shift => {
            if cfg!(target_os = "macos") {
                "⇧"
            } else {
                "Shift"
            }
        }
        Modifier::Command => {
            if cfg!(target_os = "macos") {
                "⌘"
            } else if cfg!(windows) {
                "Win"
            } else {
                "Super"
            }
        }
    }
}

pub fn key_name(key: &str) -> &str {
    if !cfg!(target_os = "macos") && key == "Delete" {
        "Backspace"
    } else {
        key
    }
}

pub fn shortcut(s: &Shortcut) -> String {
    let mut parts: Vec<_> = MODS
        .into_iter()
        .filter(|m| s.modifiers.contains(m))
        .map(symbol)
        .collect();
    parts.push(key_name(&s.key));
    parts.join(if cfg!(target_os = "macos") { "" } else { "+" })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_language_has_the_same_controls_and_format_arguments() {
        for labels in CATALOGS.iter() {
            assert_eq!(labels.len(), CATALOGS[0].len());
            for (key, value) in labels {
                assert!(CATALOGS[0].contains_key(key) && !value.is_empty(), "{key}");
                assert_eq!(
                    key.matches("%@").count(),
                    value.matches("%@").count(),
                    "{key}"
                );
            }
        }
        assert_eq!(control(2, Control::Extra(7)), "Кнопка 7");
    }
}
