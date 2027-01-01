use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use zbs_core::{Modifier, Shortcut};

fn vk(key: &str) -> Option<VIRTUAL_KEY> {
    if let [b @ (b'A'..=b'Z' | b'0'..=b'9')] = key.as_bytes() {
        return Some(*b as u16);
    }
    if let Some(n) = key
        .strip_prefix('F')
        .and_then(|s| s.parse::<u16>().ok())
        .filter(|n| (1..=12).contains(n))
    {
        return Some(VK_F1 + n - 1);
    }
    Some(match key {
        "Esc" => VK_ESCAPE,
        "Return" => VK_RETURN,
        "Delete" => VK_BACK,
        "Tab" => VK_TAB,
        "Space" => VK_SPACE,
        "Home" => VK_HOME,
        "End" => VK_END,
        "Page Up" => VK_PRIOR,
        "Page Down" => VK_NEXT,
        "←" => VK_LEFT,
        "→" => VK_RIGHT,
        "↑" => VK_UP,
        "↓" => VK_DOWN,
        "-" => VK_OEM_MINUS,
        "=" => VK_OEM_PLUS,
        "[" => VK_OEM_4,
        "]" => VK_OEM_6,
        ";" => VK_OEM_1,
        "'" => VK_OEM_7,
        "," => VK_OEM_COMMA,
        "." => VK_OEM_PERIOD,
        "/" => VK_OEM_2,
        "\\" => VK_OEM_5,
        "`" => VK_OEM_3,
        _ => return None,
    })
}

const MODIFIERS: [(Modifier, VIRTUAL_KEY, VIRTUAL_KEY); 4] = [
    (Modifier::Control, VK_LCONTROL, VK_RCONTROL),
    (Modifier::Shift, VK_LSHIFT, VK_RSHIFT),
    (Modifier::Option, VK_LMENU, VK_RMENU),
    (Modifier::Command, VK_LWIN, VK_RWIN),
];

/// Sample only modifier state at the instant of a mouse action.
pub fn layer() -> Result<Option<Modifier>, ()> {
    let mut layer = None;
    for (m, left, right) in MODIFIERS {
        // SAFETY: these are valid virtual key codes and no pointers are involved.
        if unsafe { GetAsyncKeyState(left as i32) < 0 || GetAsyncKeyState(right as i32) < 0 }
            && layer.replace(m).is_some()
        {
            return Err(());
        }
    }
    Ok(layer)
}

fn event(key: VIRTUAL_KEY, up: bool) -> INPUT {
    let extended = matches!(
        key,
        VK_HOME
            | VK_END
            | VK_PRIOR
            | VK_NEXT
            | VK_LEFT
            | VK_UP
            | VK_DOWN
            | VK_RIGHT
            | VK_LWIN
            | VK_RWIN
    );
    let mut flags = if up { KEYEVENTF_KEYUP } else { 0 };
    if extended {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: key,
                dwFlags: flags,
                ..Default::default()
            },
        },
    }
}

fn batch(shortcut: &Shortcut, held: Option<Modifier>) -> Option<Vec<INPUT>> {
    let key = vk(&shortcut.key)?;
    let mut keys = Vec::with_capacity(5);
    for (m, vk, _) in MODIFIERS {
        if shortcut.modifiers.contains(&m) && held != Some(m) {
            keys.push(vk);
        }
    }
    keys.push(key);
    Some(
        keys.iter()
            .map(|&k| event(k, false))
            .chain(keys.iter().rev().map(|&k| event(k, true)))
            .collect(),
    )
}

pub fn send(shortcut: &Shortcut, held: Option<Modifier>) -> bool {
    let Some(inputs) = batch(shortcut, held) else {
        return false;
    };
    // SAFETY: inputs stays alive throughout the call, and cbSize matches INPUT.
    let sent = unsafe {
        SendInput(
            inputs.len() as u32,
            inputs.as_ptr(),
            size_of::<INPUT>() as i32,
        )
    } as usize;
    if sent > 0 && sent < inputs.len() {
        // Release only keys sent down by this batch, never physical modifiers.
        let count = sent.min(inputs.len() - sent);
        let remaining = &inputs[inputs.len() - count..];
        unsafe {
            SendInput(count as u32, remaining.as_ptr(), size_of::<INPUT>() as i32);
        }
    }
    sent == inputs.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn events(shortcut: Shortcut, held: Option<Modifier>) -> Vec<(VIRTUAL_KEY, u32)> {
        batch(&shortcut, held)
            .unwrap()
            .iter()
            .map(|input| {
                assert_eq!(input.r#type, INPUT_KEYBOARD);
                // SAFETY: event initializes the keyboard member of the union.
                let key = unsafe { input.Anonymous.ki };
                (key.wVk, key.dwFlags)
            })
            .collect()
    }

    #[test]
    fn zoom_presets_use_the_number_row_with_control() {
        use zbs_core::Action;
        for (action, key) in [
            (Action::ZoomIn, VK_OEM_PLUS),
            (Action::ZoomOut, VK_OEM_MINUS),
            (Action::ResetZoom, VK_0),
        ] {
            assert_eq!(
                events(action.shortcut().unwrap(), None),
                [
                    (VK_LCONTROL, 0),
                    (key, 0),
                    (key, KEYEVENTF_KEYUP),
                    (VK_LCONTROL, KEYEVENTF_KEYUP),
                ]
            );
        }
    }

    #[test]
    fn desktop_switches_use_extended_arrows_and_release_both_modifiers() {
        let extended = KEYEVENTF_EXTENDEDKEY;
        let up = KEYEVENTF_KEYUP;
        for (name, key) in [("←", VK_LEFT), ("→", VK_RIGHT)] {
            let shortcut = Shortcut::new(name, &[Modifier::Command, Modifier::Control]);
            assert_eq!(
                events(shortcut, None),
                [
                    (VK_LCONTROL, 0),
                    (VK_LWIN, extended),
                    (key, extended),
                    (key, extended | up),
                    (VK_LWIN, extended | up),
                    (VK_LCONTROL, up),
                ]
            );
        }
    }

    #[test]
    fn physical_shift_is_never_released_by_the_synthetic_batch() {
        let shortcut = Shortcut::new("T", &[Modifier::Control, Modifier::Shift]);
        assert_eq!(
            events(shortcut, Some(Modifier::Shift)),
            vec![
                (VK_LCONTROL, 0),
                (VK_T, 0),
                (VK_T, KEYEVENTF_KEYUP),
                (VK_LCONTROL, KEYEVENTF_KEYUP),
            ]
        );
    }

    #[test]
    fn extended_navigation_and_function_keys() {
        assert_eq!(vk("F12"), Some(VK_F12));
        assert_eq!(vk("F13"), None);
        assert_eq!(vk("Delete"), Some(VK_BACK));
        for name in ["Home", "End", "Page Up", "Page Down", "←", "→", "↑", "↓"] {
            let key = vk(name).unwrap();
            // SAFETY: event always creates KEYBDINPUT entries.
            let entry = unsafe { event(key, true).Anonymous.ki };
            assert_eq!(entry.dwFlags, KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP);
        }
    }
}
