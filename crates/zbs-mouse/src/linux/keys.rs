use evdev::{AttributeSet, KeyCode, KeyEvent, uinput::VirtualDevice};
use std::io;
use zbs_core::{Modifier, Shortcut};

// Physical ANSI positions, including the Backspace position called Delete on Mac.
const ROWS: &[(u16, &[u8])] = &[
    (2, b"1234567890-="),
    (16, b"QWERTYUIOP[]"),
    (30, b"ASDFGHJKL;'`"),
    (43, b"\\ZXCVBNM,./"),
];
const SPECIAL: &[(&str, u16)] = &[
    ("Esc", 1),
    ("Delete", 14),
    ("Tab", 15),
    ("Return", 28),
    ("Space", 57),
    ("Home", 102),
    ("↑", 103),
    ("Page Up", 104),
    ("←", 105),
    ("→", 106),
    ("End", 107),
    ("↓", 108),
    ("Page Down", 109),
    ("F1", 59),
    ("F2", 60),
    ("F3", 61),
    ("F4", 62),
    ("F5", 63),
    ("F6", 64),
    ("F7", 65),
    ("F8", 66),
    ("F9", 67),
    ("F10", 68),
    ("F11", 87),
    ("F12", 88),
];

fn key(name: &str) -> Option<KeyCode> {
    if name.len() == 1 {
        for &(offset, row) in ROWS {
            if let Some(i) = row.iter().position(|c| *c == name.as_bytes()[0]) {
                return Some(KeyCode(offset + i as u16));
            }
        }
    }
    SPECIAL
        .iter()
        .find_map(|&(label, k)| (label == name).then_some(KeyCode(k)))
}

fn modifier(m: Modifier) -> KeyCode {
    match m {
        Modifier::Control => KeyCode::KEY_LEFTCTRL,
        Modifier::Option => KeyCode::KEY_LEFTALT,
        Modifier::Command => KeyCode::KEY_LEFTMETA,
        Modifier::Shift => KeyCode::KEY_LEFTSHIFT,
    }
}

pub fn create() -> io::Result<VirtualDevice> {
    let mut keys = AttributeSet::new();
    for &(offset, row) in ROWS {
        for i in 0..row.len() {
            keys.insert(KeyCode(offset + i as u16));
        }
    }
    for &(_, k) in SPECIAL {
        keys.insert(KeyCode(k));
    }
    for m in Modifier::ALL {
        keys.insert(modifier(m));
    }
    VirtualDevice::builder()?
        .name("ZBS Mouse shortcuts")
        .with_keys(&keys)?
        .build()
}

pub fn send(
    keyboard: &mut VirtualDevice,
    shortcut: &Shortcut,
    held: Option<Modifier>,
) -> io::Result<()> {
    let key = key(&shortcut.key).ok_or_else(|| io::Error::other("Unsupported shortcut"))?;
    let mods: Vec<_> = shortcut
        .modifiers
        .iter()
        .copied()
        .filter(|m| Some(*m) != held)
        .map(modifier)
        .collect();
    let down: Vec<_> = mods
        .iter()
        .copied()
        .chain([key])
        .map(|k| *KeyEvent::new(k, 1))
        .collect();
    let up: Vec<_> = down
        .iter()
        .rev()
        .map(|e| *KeyEvent::new(KeyCode(e.code()), 0))
        .collect();
    let pressed = keyboard.emit(&down);
    let released = keyboard.emit(&up);
    pressed.and(released)
}
