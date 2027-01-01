//! Quartz virtual key codes use physical ANSI positions, independent of the layout.
use objc2_core_foundation::CFRetained;
use objc2_core_graphics::{CGEvent, CGEventFlags as Flags, CGEventSource, CGEventSourceStateID};
use zbs_core::{Action, Binding, Decision, Modifier, Shortcut};

pub const CHROME: &str = "com.google.Chrome";
pub const ITERM: &str = "com.googlecode.iterm2";

pub fn switches_spaces(shortcut: &Shortcut) -> bool {
    matches!(shortcut.key.as_str(), "←" | "→") && shortcut.modifiers == [Modifier::Control]
}

fn space_chord(arrow: u16, held: Option<Modifier>) -> impl Iterator<Item = (u16, bool, Flags)> {
    const LEFT_CONTROL: u16 = 59;
    // Hardware arrows carry both flags. Mission Control can ignore a Control flag alone.
    let flags = Flags::MaskControl | Flags::MaskSecondaryFn | Flags::MaskNumericPad;
    let press_control = held != Some(Modifier::Control);
    let restore = held.map(super::input::flag).unwrap_or_else(Flags::empty);
    [
        press_control.then_some((LEFT_CONTROL, true, Flags::MaskControl)),
        Some((arrow, true, flags)),
        Some((arrow, false, flags)),
        press_control.then_some((LEFT_CONTROL, false, restore)),
    ]
    .into_iter()
    .flatten()
}

/// Allocate the entire chord before posting so failure cannot leave Control down.
pub fn space_events(arrow: u16, held: Option<Modifier>) -> Option<Vec<CFRetained<CGEvent>>> {
    let source = CGEventSource::new(CGEventSourceStateID::HIDSystemState)?;
    space_chord(arrow, held)
        .map(|(key, down, flags)| {
            let event = CGEvent::new_keyboard_event(Some(&source), key, down)?;
            CGEvent::set_flags(Some(&event), flags);
            Some(event)
        })
        .collect()
}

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
        ZoomIn => ("=", &[Cmd]),
        ZoomOut => ("-", &[Cmd]),
        ResetZoom => ("0", &[Cmd]),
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
    fn space_switch_uses_complete_control_and_arrow_events_without_posting() {
        let ctrl = Flags::MaskControl;
        let arrow = ctrl | Flags::MaskSecondaryFn | Flags::MaskNumericPad;
        for (name, key) in [("←", 123), ("→", 124)] {
            assert!(switches_spaces(&Shortcut::new(name, &[Modifier::Control])));
            let sequence = space_chord(code(name).unwrap(), None).collect::<Vec<_>>();
            assert_eq!(
                sequence,
                [
                    (59, true, ctrl),
                    (key, true, arrow),
                    (key, false, arrow),
                    (59, false, Flags::empty()),
                ]
            );
            let held = space_chord(code(name).unwrap(), Some(Modifier::Control));
            assert_eq!(held.collect::<Vec<_>>(), &sequence[1..3]);
            let shifted = space_chord(code(name).unwrap(), Some(Modifier::Shift));
            assert_eq!(shifted.last(), Some((59, false, Flags::MaskShift)));
        }
        for other in [
            Shortcut::new("←", &[Modifier::Command, Modifier::Option]),
            Shortcut::new("→", &[Modifier::Control, Modifier::Shift]),
            Shortcut::new("Tab", &[Modifier::Control]),
        ] {
            assert!(!switches_spaces(&other));
        }
    }

    #[test]
    fn browser_zoom_uses_command_and_the_number_row() {
        for (action, key, keycode) in [
            (Action::ZoomIn, "=", 24),
            (Action::ZoomOut, "-", 27),
            (Action::ResetZoom, "0", 29),
        ] {
            assert_eq!(
                resolve(&Binding::new(action), "com.apple.Safari"),
                Decision::Send(Shortcut::new(key, &[Modifier::Command]))
            );
            assert_eq!(code(key), Some(keycode));
        }
    }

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
