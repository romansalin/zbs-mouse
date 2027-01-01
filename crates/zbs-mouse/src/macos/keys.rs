//! Quartz virtual key codes use physical ANSI positions, independent of the layout.
use zbs_core::{Action, Binding, Decision, Modifier, Shortcut};

pub const CHROME: &str = "com.google.Chrome";
pub const ITERM: &str = "com.googlecode.iterm2";

pub fn resolve(rule: &Binding, app: &str) -> Decision {
    use Action::*;
    use Modifier::{Command as Cmd, Control as Ctrl, Option as Alt, Shift};
    let (key, modifiers): (&str, &[Modifier]) = match rule.action {
        Passthrough => return Decision::Pass,
        Disabled => return Decision::Consume,
        Custom => return rule.shortcut.clone().map_or(Decision::Pass, Decision::Send),
        PreviousTab if app == CHROME => ("←", &[Cmd, Alt]),
        NextTab if app == CHROME => ("→", &[Cmd, Alt]),
        PreviousTab if app == ITERM => ("[", &[Cmd, Shift]),
        NextTab if app == ITERM => ("]", &[Cmd, Shift]),
        PreviousTab => ("Tab", &[Ctrl, Shift]),
        NextTab => ("Tab", &[Ctrl]),
        NewTab => ("T", &[Cmd]),
        CloseTab => ("W", &[Cmd]),
        ReopenTab => ("T", &[Cmd, Shift]),
        Back | PreviousPane => ("[", &[Cmd]),
        Forward | NextPane => ("]", &[Cmd]),
        Reload => ("R", &[Cmd]),
        Address => ("L", &[Cmd]),
        SplitVertical => ("D", &[Cmd]),
        SplitHorizontal => ("D", &[Cmd, Shift]),
        Copy => ("C", &[Cmd]),
        Paste => ("V", &[Cmd]),
        Cut => ("X", &[Cmd]),
        Undo => ("Z", &[Cmd]),
        Redo => ("Z", &[Cmd, Shift]),
        SelectAll => ("A", &[Cmd]),
        Find => ("F", &[Cmd]),
        NewWindow => ("N", &[Cmd]),
        Minimize => ("M", &[Cmd]),
        Fullscreen => ("F", &[Ctrl, Cmd]),
        Hide => ("H", &[Cmd]),
    };
    Decision::Send(Shortcut::new(key, modifiers))
}

pub fn code(key: &str) -> Option<u16> {
    Some(match key {
        "A" => 0,
        "S" => 1,
        "D" => 2,
        "F" => 3,
        "H" => 4,
        "G" => 5,
        "Z" => 6,
        "X" => 7,
        "C" => 8,
        "V" => 9,
        "B" => 11,
        "Q" => 12,
        "W" => 13,
        "E" => 14,
        "R" => 15,
        "Y" => 16,
        "T" => 17,
        "1" => 18,
        "2" => 19,
        "3" => 20,
        "4" => 21,
        "6" => 22,
        "5" => 23,
        "=" => 24,
        "9" => 25,
        "7" => 26,
        "-" => 27,
        "8" => 28,
        "0" => 29,
        "]" => 30,
        "O" => 31,
        "U" => 32,
        "[" => 33,
        "I" => 34,
        "P" => 35,
        "Return" => 36,
        "L" => 37,
        "J" => 38,
        "'" => 39,
        "K" => 40,
        ";" => 41,
        "\\" => 42,
        "," => 43,
        "/" => 44,
        "N" => 45,
        "M" => 46,
        "." => 47,
        "Tab" => 48,
        "Space" => 49,
        "`" => 50,
        "Delete" => 51,
        "Esc" => 53,
        "Home" => 115,
        "Page Up" => 116,
        "End" => 119,
        "Page Down" => 121,
        "←" => 123,
        "→" => 124,
        "↓" => 125,
        "↑" => 126,
        "F1" => 122,
        "F2" => 120,
        "F3" => 99,
        "F4" => 118,
        "F5" => 96,
        "F6" => 97,
        "F7" => 98,
        "F8" => 100,
        "F9" => 101,
        "F10" => 109,
        "F11" => 103,
        "F12" => 111,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tabs_follow_the_actual_target_even_for_inherited_bindings() {
        use Modifier::*;
        let next = Binding::new(Action::NextTab);
        for (app, key, mods) in [
            (CHROME, "→", vec![Command, Option]),
            (ITERM, "]", vec![Command, Shift]),
            ("com.apple.Safari", "Tab", vec![Control]),
        ] {
            assert_eq!(
                resolve(&next, app),
                Decision::Send(Shortcut::new(key, &mods))
            );
        }
        assert_eq!(code("A"), Some(0));
        assert_eq!(code("→"), Some(124));
        assert_eq!(code("F12"), Some(111));
        assert_eq!(code("unknown"), None);
    }
}
