//! Match the visible label, the English action name and common keyboard notation.
use super::labels;
use zbs_core::Action;

pub(super) fn terms(action: Action, title: &str, group: &str, locale: i32) -> String {
    let alias = match action {
        Action::NewTab => "Open tab",
        Action::ReopenTab => "Restore tab",
        Action::Reload => "Refresh page",
        Action::Address => "URL",
        Action::Find => "Search",
        Action::ZoomIn => "Enlarge",
        Action::ZoomOut => "Shrink",
        Action::ResetZoom => "Actual size",
        _ => "",
    };
    format!("{title} {group} {alias} {}", labels::text(locale, alias))
}

/// Match a complete chord so that e.g. Cmd+T doesn't also select Shift+Cmd+T.
pub(super) fn chord(raw: &str) -> Option<String> {
    let mut key = raw
        .trim()
        .to_lowercase()
        .replace('⌘', "cmd+")
        .replace('⌥', "alt+")
        .replace('⌃', "ctrl+")
        .replace('⇧', "shift+");
    if key.ends_with("++") {
        key.pop();
        key.push('=');
    }
    let (modifiers, key) = key.rsplit_once('+')?;
    let mut parts = Vec::new();
    for token in modifiers.split('+') {
        parts.push(match token.trim() {
            "control" | "ctrl" => "ctrl",
            "option" | "opt" | "alt" => "alt",
            "command" | "cmd" | "win" | "windows" | "super" | "meta" => "meta",
            "shift" => "shift",
            _ => return None,
        });
    }
    parts.sort_unstable();
    parts.push(match key.trim() {
        "" => return None,
        "left" => "←",
        "right" => "→",
        "up" => "↑",
        "down" => "↓",
        "enter" => "return",
        "escape" => "esc",
        other => other,
    });
    Some(parts.join("+"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyboard_notation_preserves_key_and_modifiers() {
        for (query, label) in [
            ("cmd + t", "⌘T"),
            ("command+shift+t", "⇧⌘T"),
            ("option+cmd+left", "⌥⌘←"),
            ("ctrl++", "Ctrl+="),
            ("Control+Shift+Tab", "⌃⇧Tab"),
            ("win+ctrl+right", "Ctrl+Win+→"),
        ] {
            assert!(chord(query).is_some());
            assert_eq!(chord(query), chord(label));
        }
        assert_ne!(chord("cmd+t"), chord("⇧⌘T"));
        assert_ne!(chord("ctrl+t"), chord("⌘T"));
        assert_eq!(chord("C++"), None);
        assert_eq!(chord("Tab"), None);
    }
}
