use std::{fs, time::Duration};
use zbs_core::*;

const EXAMPLE: &[u8] = include_bytes!("../../../docs/config.example.json");

#[test]
fn zoom_presets_keep_stable_ids_and_desktop_shortcuts() {
    use Modifier::{Control, Shift};
    for (name, action, key) in [
        ("zoomIn", Action::ZoomIn, "="),
        ("zoomOut", Action::ZoomOut, "-"),
        ("resetZoom", Action::ResetZoom, "0"),
    ] {
        let rule = Binding::new(action);
        let json = serde_json::json!({"action": name});
        assert_eq!(serde_json::to_value(&rule).unwrap(), json);
        assert_eq!(serde_json::from_value::<Binding>(json).unwrap(), rule);
        assert_eq!(rule.resolved(), Some(Shortcut::new(key, &[Control])));
        assert!(rule.supports_layer(Some(Control)));
        assert!(!rule.supports_layer(Some(Shift)));
    }
}

#[test]
fn documented_configuration_preserves_physical_modifiers() {
    let config = Configuration::parse(EXAMPLE).unwrap();
    let mouse = &config.mice["046d:b03e"];
    assert_eq!(
        mouse
            .binding("com.google.Chrome", Control::TiltRight, None)
            .unwrap()
            .action,
        Action::NextTab
    );
    assert_eq!(
        mouse
            .binding("other", Control::Middle, Some(Modifier::Option))
            .unwrap()
            .action,
        Action::Copy
    );
    assert_eq!(
        mouse
            .binding(
                "com.googlecode.iterm2",
                Control::Middle,
                Some(Modifier::Option)
            )
            .unwrap()
            .action,
        Action::Passthrough
    );
    assert_eq!(
        mouse
            .binding(
                "com.googlecode.iterm2",
                Control::Middle,
                Some(Modifier::Shift)
            )
            .unwrap()
            .shortcut,
        Some(Shortcut::new("D", &[Modifier::Command, Modifier::Shift]))
    );
    assert_eq!(
        serde_json::to_value(config).unwrap(),
        serde_json::from_slice::<serde_json::Value>(EXAMPLE).unwrap()
    );
}

#[test]
fn only_remappable_buttons_have_canonical_identifiers() {
    for number in 0..=255 {
        let button = Control::button(number);
        assert_eq!(button.is_some(), (3..=32).contains(&number));
        if let Some(button) = button {
            assert_eq!(button.to_string().parse::<Control>().unwrap(), button);
        }
    }
    for invalid in [
        "button3",
        "button05",
        "button06",
        "button33",
        "left",
        "wheel",
        "shift+back",
    ] {
        assert!(invalid.parse::<Control>().is_err());
    }
    assert_eq!(Control::tilt(false, true), Control::TiltRight);
}

#[test]
fn profile_exceptions_and_named_shortcuts_resolve_at_their_owner() {
    let mut mouse = Mouse::new("Test");
    for (profile, key) in [(COMMON, "K"), ("editor", "L")] {
        mouse
            .named_shortcuts
            .entry(profile.into())
            .or_default()
            .insert("link".into(), Shortcut::new(key, &[Modifier::Control]));
        mouse.profiles.entry(profile.into()).or_default();
    }
    let mut binding = Binding::new(Action::Custom);
    binding.shortcut_name = Some("link".into());
    mouse
        .profiles
        .get_mut(COMMON)
        .unwrap()
        .insert("back".into(), binding);
    let inherited = mouse.binding("editor", Control::Back, None).unwrap();
    assert_eq!(inherited.shortcut.unwrap().key, "K");
    mouse
        .profiles
        .get_mut("editor")
        .unwrap()
        .insert("back".into(), Binding::new(Action::Passthrough));
    assert_eq!(
        mouse.binding("editor", Control::Back, None).unwrap().action,
        Action::Passthrough
    );
    mouse.enabled = false;
    assert!(mouse.binding("other", Control::Back, None).is_none());
}

#[test]
fn failed_delivery_never_swallows_a_press_or_starts_a_burst() {
    let mut router = Router::default();
    let b = Binding::new(Action::NextTab);
    for phase in [Phase::Down, Phase::Drag, Phase::Up, Phase::Scroll] {
        assert_eq!(
            router.route(
                Control::Middle,
                phase,
                None,
                Some(&b),
                Duration::ZERO,
                |_| false
            ),
            Decision::Pass
        );
    }
    let mut second = Router::default();
    let click = |r: &mut Router, phase, binding: Option<&Binding>| {
        r.route(
            Control::Middle,
            phase,
            None,
            binding,
            Duration::ZERO,
            |_| true,
        )
    };
    assert_eq!(
        click(&mut router, Phase::Down, Some(&b)),
        Decision::Send(Shortcut::new("Tab", &[Modifier::Control]))
    );
    assert_eq!(click(&mut second, Phase::Up, None), Decision::Pass);
    assert_eq!(click(&mut router, Phase::Drag, None), Decision::Consume);
    assert_eq!(click(&mut router, Phase::Up, None), Decision::Consume);
    assert_eq!(click(&mut router, Phase::Up, None), Decision::Pass);
}

#[test]
fn tilt_is_per_device_and_resets_on_layer_action_or_quiet_gap() {
    let mut router = Router::default();
    let tilt = |r: &mut Router, ms, modifier, action| {
        r.route(
            Control::TiltRight,
            Phase::Scroll,
            modifier,
            Some(&Binding::new(action)),
            Duration::from_millis(ms),
            |_| true,
        )
    };
    let next = Action::NextTab;
    let send = Decision::Send(next.shortcut().unwrap());
    assert_eq!(tilt(&mut router, 0, None, next), send);
    assert_eq!(tilt(&mut router, 159, None, next), Decision::Consume);
    assert_eq!(tilt(&mut Router::default(), 160, None, next), send);
    assert_eq!(tilt(&mut router, 319, None, next), send);
    assert_eq!(tilt(&mut router, 320, Some(Modifier::Control), next), send);
    assert_eq!(
        tilt(&mut router, 325, None, Action::Passthrough),
        Decision::Pass
    );
    assert_eq!(tilt(&mut router, 326, None, next), send);
    assert_eq!(
        tilt(&mut router, 327, None, Action::Disabled),
        Decision::Consume
    );
    assert_eq!(tilt(&mut router, 328, None, next), send);
}

#[test]
fn rejects_unknown_fields_and_broken_references() {
    let config = String::from_utf8(EXAMPLE.to_owned()).unwrap();
    for (old, new) in [
        ("version", "newVersion"),
        ("reverseTilt", "typo"),
        ("tiltLeft", "button03"),
        ("shift+middle", "ctrl+middle"),
        ("command", "shift"),
        ("custom", "paste"),
        ("046d:b03e", "046D:B03E"),
    ] {
        assert!(
            Configuration::parse(config.replace(old, new).as_bytes()).is_err(),
            "{new}"
        );
    }
}

#[test]
fn duplicate_keys_never_overwrite_another_rule_or_device() {
    let mouse = r#"{"name":"Test","enabled":true,"reverseTilt":false,"profiles":{"*":{}}}"#;
    let device = format!(r#""1234:abcd":{mouse}"#);
    let raw = format!(r#"{{"version":1,"mice":{{{device}}}}}"#);
    assert!(Configuration::parse(raw.as_bytes()).is_ok());
    for duplicate in [
        raw.replace(&device, &format!("{device},{device}")),
        raw.replace(r#""*":{}"#, r#""*":{},"*":{}"#),
        raw.replace(
            r#""*":{}"#,
            r#""*":{"middle":{"action":"copy"},"middl\u0065":{"action":"paste"}}"#,
        ),
        raw.replace(
            r#""profiles""#,
            r#""controlNames":{"back":"X","back":"Y"},"profiles""#,
        ),
        raw.replace(
            r#""profiles""#,
            r#""namedShortcuts":{"*":{"Copy":{"key":"C","modifiers":[]},"Copy":{"key":"V","modifiers":[]}}},"profiles""#,
        ),
    ] {
        assert!(Configuration::parse(duplicate.as_bytes()).is_err(), "{duplicate}");
    }
}

#[test]
fn a_missing_optional_field_is_distinct_from_explicit_null() {
    let config = std::str::from_utf8(EXAMPLE).unwrap();
    for name in ["shortcut", "shortcutName"] {
        let raw = config.replace(
            r#""action": "copy""#,
            &format!(r#""action":"copy","{name}":null"#),
        );
        assert!(Configuration::parse(raw.as_bytes()).is_err(), "{name}");
    }
}

#[test]
fn only_the_named_version_one_json_structure_is_accepted() {
    let config = std::str::from_utf8(EXAMPLE).unwrap();
    for raw in [
        r#"[1,{}]"#.to_string(),
        r#"{"version":1,"mice":{"abcd:0000":["A",true,false,{"*":{}}]}}"#.to_string(),
        config.replace(r#"{ "action": "copy" }"#, r#"["copy"]"#),
        config.replace(r#""copy""#, r#"{"copy":null}"#),
        config.replace(
            r#"{ "key": "D", "modifiers": ["command", "shift"] }"#,
            r#"["D", ["command","shift"]]"#,
        ),
    ] {
        assert!(Configuration::parse(raw.as_bytes()).is_err(), "{raw}");
    }
    let raw = config.replace(
        r#""profiles":"#,
        r#""namedShortcuts":{},"controlNames":{},"learnedControls":[],"profiles":"#,
    );
    assert!(Configuration::parse(raw.as_bytes()).is_ok());
}

#[test]
fn a_compiled_profile_is_identical_to_per_event_lookup() {
    let mut mouse = Configuration::parse(EXAMPLE)
        .unwrap()
        .mice
        .remove("046d:b03e")
        .unwrap();
    mouse
        .named_shortcuts
        .entry(COMMON.into())
        .or_default()
        .insert("home".into(), Shortcut::new("Home", &[]));
    let mut named = Binding::new(Action::Custom);
    named.shortcut_name = Some("home".into());
    mouse
        .profiles
        .get_mut(COMMON)
        .unwrap()
        .insert("back".into(), named);
    for app in [
        COMMON,
        "com.apple.Safari",
        "com.googlecode.iterm2",
        "unknown",
    ] {
        let profile = mouse.resolved_profile(app);
        for c in [
            Control::Middle,
            Control::TiltLeft,
            Control::TiltRight,
            Control::Back,
        ] {
            for m in std::iter::once(None).chain(Modifier::ALL.map(Some)) {
                let expected = mouse
                    .binding(app, c, m)
                    .filter(|b| b.action != Action::Passthrough);
                assert_eq!(profile.get(&c.slot(m)), expected.as_ref());
            }
        }
    }
}

#[test]
fn canonical_shortcut_names_resolve_without_changing_the_users_spelling() {
    let mut mouse = Mouse::new("Test");
    let decomposed = "Cafe\u{301}";
    let mut named = Binding::new(Action::Custom);
    named.shortcut_name = Some("Café".into());
    mouse
        .profiles
        .get_mut(COMMON)
        .unwrap()
        .insert("middle".into(), named);
    let shortcut = Shortcut::new("C", &[Modifier::Command]);
    mouse
        .named_shortcuts
        .entry(COMMON.into())
        .or_default()
        .insert(decomposed.into(), shortcut.clone());
    let mut config = Configuration::default();
    config.mice.insert("1234:abcd".into(), mouse);
    let raw = serde_json::to_vec(&config).unwrap();
    let loaded = Configuration::parse(&raw).unwrap();
    assert_eq!(loaded, config);
    let mouse = config.mice.get_mut("1234:abcd").unwrap();
    assert_eq!(
        mouse.resolved_profile("app")["middle"].shortcut.as_ref(),
        Some(&shortcut)
    );
    mouse
        .named_shortcuts
        .get_mut(COMMON)
        .unwrap()
        .insert("Café".into(), shortcut);
    assert!(config.validate().is_err());
    assert!(!valid_name("a\u{200B}b"));
    assert!(matches!(
        Configuration::parse(br#"{"version":2,"mice":{},"future":1}"#),
        Err(ConfigError::Version(2))
    ));
}

#[test]
fn equivalent_profile_spellings_preserve_exceptions_and_delete_owned_names() {
    let mut mouse = Mouse::new("Test");
    let app = "Café";
    let alternate = "Cafe\u{301}";
    mouse
        .profiles
        .get_mut(COMMON)
        .unwrap()
        .insert("middle".into(), Binding::new(Action::CloseTab));
    let mut link = Binding::new(Action::Custom);
    link.shortcut_name = Some("Edit".into());
    mouse.profiles.insert(
        app.into(),
        Profile::from([
            ("middle".into(), Binding::new(Action::Passthrough)),
            ("back".into(), link),
        ]),
    );
    let shortcut = Shortcut::new("E", &[Modifier::Control]);
    mouse
        .named_shortcuts
        .entry(alternate.into())
        .or_default()
        .insert("Edit".into(), shortcut.clone());
    assert_eq!(
        mouse
            .binding(alternate, Control::Middle, None)
            .unwrap()
            .action,
        Action::Passthrough
    );
    let prepared = mouse.resolved_profile(alternate);
    assert!(!prepared.contains_key("middle"));
    assert_eq!(prepared["back"].shortcut.as_ref(), Some(&shortcut));
    assert!(mouse.has_rules_for(&[Control::Back], Some(alternate), true));
    assert_eq!(mouse.profile_name(alternate, false), Some(app));
    assert_eq!(
        mouse.profile_name(&alternate.to_uppercase(), true),
        Some(app)
    );
    mouse.remove_profile(app);
    mouse.remove_profile(COMMON);
    assert!(mouse.named_shortcuts.is_empty());
    assert_eq!(mouse.profiles.keys().collect::<Vec<_>>(), vec![COMMON]);
    assert_eq!(
        mouse
            .binding(alternate, Control::Middle, None)
            .unwrap()
            .action,
        Action::CloseTab
    );
}

#[test]
fn concurrent_edits_survive() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sub/config.json");
    let (mut file, config) = ConfigFile::open(&path).unwrap();
    file.save(&config).unwrap();
    fs::write(&path, EXAMPLE).unwrap();
    assert!(file.save(&config).is_err());
    assert_eq!(fs::read(&path).unwrap(), EXAMPLE);
}

#[cfg(unix)]
#[test]
fn existing_symlink_survives_saves() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("target");
    let link = dir.path().join("link");
    fs::write(&target, EXAMPLE).unwrap();
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let (mut file, _) = ConfigFile::open(&link).unwrap();
    file.save(&Configuration::default()).unwrap();
    assert!(link.is_symlink());
    assert_eq!(
        Configuration::parse(&fs::read(target).unwrap()).unwrap(),
        Configuration::default()
    );
}

#[test]
fn never_inject_a_different_chord_by_accident() {
    let mut router = Router::default();
    for layer in [Modifier::Shift, Modifier::Option, Modifier::Command] {
        let binding = Binding::new(Action::NewTab);
        assert!(!binding.supports_layer(Some(layer)));
        assert_eq!(
            router.route(
                Control::Middle,
                Phase::Down,
                Some(layer),
                Some(&binding),
                Duration::ZERO,
                |_| panic!("unexpected shortcut")
            ),
            Decision::Pass
        );
    }
    assert!(Binding::new(Action::ReopenTab).supports_layer(Some(Modifier::Shift)));
}

#[test]
fn a_session_needs_a_reachable_action_for_the_selected_mouse() {
    let mut mouse = Mouse::new("Test");
    let controls = &[Control::Middle];
    let has = |mouse: &Mouse, profile| mouse.has_rules_for(controls, profile, true);
    let common = mouse.profiles.get_mut(COMMON).unwrap();
    common.insert("button6".into(), Binding::new(Action::Copy));
    common.insert("middle".into(), Binding::new(Action::Hide));
    common.insert("shift+middle".into(), Binding::new(Action::NewTab));
    assert!(!has(&mouse, None));
    mouse
        .profiles
        .entry("editor".into())
        .or_default()
        .insert("shift+middle".into(), Binding::new(Action::ReopenTab));
    assert!(has(&mouse, None));
    assert!(!has(&mouse, Some(COMMON)));
    assert!(!mouse.has_rules_for(controls, Some("editor"), false));
    mouse
        .profiles
        .get_mut(COMMON)
        .unwrap()
        .insert("middle".into(), Binding::new(Action::Disabled));
    assert!(mouse.has_rules_for(controls, Some("editor"), false));
    mouse
        .profiles
        .get_mut("editor")
        .unwrap()
        .insert("middle".into(), Binding::new(Action::Passthrough));
    assert!(!mouse.has_rules_for(controls, Some("editor"), false));
    mouse.enabled = false;
    assert!(!has(&mouse, None));
}

#[test]
fn only_one_writer_can_replace_the_same_revision() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    fs::write(&path, EXAMPLE).unwrap();
    let barrier = std::sync::Barrier::new(6);
    std::thread::scope(|scope| {
        let writers = (0..6)
            .map(|index| {
                let barrier = &barrier;
                let (mut file, mut config) = ConfigFile::open(&path).unwrap();
                scope.spawn(move || {
                    config.mice.get_mut("046d:b03e").unwrap().name = index.to_string();
                    barrier.wait();
                    file.save(&config).is_ok()
                })
            })
            .collect::<Vec<_>>();
        assert_eq!(
            writers
                .into_iter()
                .map(|w| w.join().unwrap())
                .filter(|ok| *ok)
                .count(),
            1
        );
    });
    Configuration::parse(&fs::read(path).unwrap()).unwrap();
}
