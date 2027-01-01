use super::{Binding, Control, Mouse, Shortcut, equivalent, lookup, valid_name};
use std::collections::BTreeMap;

impl Mouse {
    pub fn rename(&mut self, control: Control, name: Option<&str>) -> bool {
        match name {
            Some(value) if valid_name(value) => {
                self.control_names.insert(control.to_string(), value.into());
            }
            Some(_) => return false,
            None => {
                self.control_names.remove(&control.to_string());
            }
        }
        true
    }

    pub fn learn(&mut self, control: Control) {
        let mut add = |c: Control| {
            let key = c.to_string();
            if !self.learned_controls.contains(&key) {
                self.learned_controls.push(key);
            }
        };
        match control {
            Control::TiltLeft | Control::TiltRight => {
                add(Control::TiltLeft);
                add(Control::TiltRight);
            }
            Control::Extra(n) if !(6..=32).contains(&n) => {}
            _ => add(control),
        }
    }

    pub fn available(&self, reported: &[Control]) -> Vec<Control> {
        let learned = self
            .learned_controls
            .iter()
            .filter_map(|s| s.parse::<Control>().ok())
            .collect::<Vec<_>>();
        Control::all()
            .filter(|c| reported.contains(c) || learned.contains(c))
            .collect()
    }

    pub fn shortcuts(&self, app: &str) -> Option<&BTreeMap<String, Shortcut>> {
        lookup(&self.named_shortcuts, app)
    }

    fn shortcut_owner(&self, app: &str) -> Option<String> {
        let profile = self.profile_name(app, false)?;
        Some(
            self.named_shortcuts
                .keys()
                .find(|k| equivalent(k, profile))
                .map_or(profile, String::as_str)
                .to_owned(),
        )
    }

    /// A rename updates references in its own profile. Validate everything
    /// before mutating either map, including canonical Unicode collisions.
    pub fn save_shortcut(
        &mut self,
        app: &str,
        name: &str,
        shortcut: Shortcut,
        original: Option<&str>,
    ) -> bool {
        if !valid_name(name) || !shortcut.valid() {
            return false;
        }
        let Some(owner) = self.shortcut_owner(app) else {
            return false;
        };
        let existing = self.named_shortcuts.get(&owner);
        if existing.is_some_and(|map| lookup(map, name).is_some())
            && !original.is_some_and(|old| equivalent(old, name))
        {
            return false;
        }
        if let Some(old) = original {
            let Some(map) = self.named_shortcuts.get_mut(&owner) else {
                return false;
            };
            let count = map.len();
            map.retain(|key, _| !equivalent(key, old));
            if count == map.len() {
                return false;
            }
            self.replace_references(app, old, Binding::named(name));
        }
        self.named_shortcuts
            .entry(owner)
            .or_default()
            .insert(name.into(), shortcut);
        true
    }

    /// Removing a reusable action leaves each existing button with its own copy.
    pub fn remove_shortcut(&mut self, app: &str, name: &str) -> bool {
        let Some(owner) = self.shortcut_owner(app) else {
            return false;
        };
        let Some(map) = self.named_shortcuts.get_mut(&owner) else {
            return false;
        };
        let Some(shortcut) = lookup(map, name).cloned() else {
            return false;
        };
        map.retain(|key, _| !equivalent(key, name));
        if map.is_empty() {
            self.named_shortcuts.remove(&owner);
        }
        self.replace_references(app, name, Binding::custom(shortcut));
        true
    }

    fn replace_references(&mut self, app: &str, name: &str, replacement: Binding) {
        if let Some((_, profile)) = self
            .profiles
            .iter_mut()
            .find(|(key, _)| equivalent(key, app))
        {
            for binding in profile.values_mut() {
                if binding
                    .shortcut_name
                    .as_ref()
                    .is_some_and(|n| equivalent(n, name))
                {
                    *binding = replacement.clone();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{COMMON, Modifier};

    #[test]
    fn named_edits_preserve_references_and_declaring_profile() {
        let mut m = Mouse::new("Example");
        m.profiles.insert("Café".into(), BTreeMap::new());
        let app = "Cafe\u{301}";
        let old = Shortcut::new("T", &[Modifier::Control]);
        let new = Shortcut::new("W", &[Modifier::Control]);
        for name in [COMMON, app] {
            assert!(m.save_shortcut(name, "É", old.clone(), None));
            let actual = m.profile_name(name, false).unwrap().to_owned();
            m.profiles
                .get_mut(&actual)
                .unwrap()
                .insert("middle".into(), Binding::named("E\u{301}"));
        }
        let before = m.clone();
        assert!(!m.save_shortcut(app, "E\u{301}", new.clone(), None));
        assert!(!m.save_shortcut(app, "other", new.clone(), Some("missing")));
        assert_eq!(m, before);
        assert!(m.save_shortcut(app, "new", new.clone(), Some("E\u{301}")));
        assert_eq!(
            m.binding("Café", Control::Middle, None),
            Some(Binding::custom(new.clone()))
        );
        assert!(m.remove_shortcut(app, "new"));
        assert_eq!(m.profiles["Café"]["middle"], Binding::custom(new));
        assert_eq!(
            m.binding("another", Control::Middle, None),
            Some(Binding::custom(old))
        );
    }

    #[test]
    fn learned_tilt_is_paired_and_labels_survive_profile_removal() {
        let mut m = Mouse::new("Example");
        m.learn(Control::TiltRight);
        m.learn(Control::TiltLeft);
        assert_eq!(m.learned_controls.len(), 2);
        assert_eq!(
            m.available(&[Control::Middle, Control::TiltLeft]),
            [Control::TiltLeft, Control::TiltRight, Control::Middle]
        );
        assert!(m.rename(Control::Middle, Some("Wheel")));
        assert!(!m.rename(Control::Middle, Some(" ")));
        m.remove_profile(COMMON);
        assert_eq!(m.control_names["middle"], "Wheel");
        assert!(m.rename(Control::Middle, None));
        assert!(m.control_names.is_empty());
    }
}
