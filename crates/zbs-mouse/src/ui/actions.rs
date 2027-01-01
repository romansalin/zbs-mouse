use super::*;
use zbs_core::{Decision, Profile};

const ACTIONS: &[(Action, &str, &str)] = &[
    (Action::Passthrough, "System default", ""),
    (Action::Disabled, "Disable button", ""),
    (Action::Custom, "Custom shortcut…", ""),
    (Action::PreviousTab, "Previous tab", "Tabs"),
    (Action::NextTab, "Next tab", "Tabs"),
    (Action::NewTab, "New tab", "Tabs"),
    (Action::CloseTab, "Close tab", "Tabs"),
    (Action::ReopenTab, "Reopen closed tab", "Tabs"),
    (Action::Back, "Go back", "Navigation"),
    (Action::Forward, "Go forward", "Navigation"),
    (Action::Reload, "Reload page", "Navigation"),
    (Action::Address, "Focus address bar", "Navigation"),
    (Action::ZoomIn, "Zoom in", "Zoom"),
    (Action::ZoomOut, "Zoom out", "Zoom"),
    (Action::ResetZoom, "Reset zoom", "Zoom"),
    (Action::PreviousPane, "Previous pane", "iTerm2"),
    (Action::NextPane, "Next pane", "iTerm2"),
    (Action::SplitVertical, "Split vertically", "iTerm2"),
    (Action::SplitHorizontal, "Split horizontally", "iTerm2"),
    (Action::Copy, "Copy", "Edit"),
    (Action::Paste, "Paste", "Edit"),
    (Action::Cut, "Cut", "Edit"),
    (Action::Undo, "Undo", "Edit"),
    (Action::Redo, "Redo", "Edit"),
    (Action::SelectAll, "Select all", "Edit"),
    (Action::Find, "Find", "Edit"),
    (Action::NewWindow, "New window", "Window"),
    (Action::Minimize, "Minimize", "Window"),
    (Action::Fullscreen, "Toggle full screen", "Window"),
    (Action::Hide, "Hide application", "Window"),
];

fn resolve(rule: &Binding, app: &str) -> Decision {
    #[cfg(target_os = "macos")]
    return platform::keys::resolve(rule, app);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = app;
        if rule.action == Action::Disabled {
            Decision::Consume
        } else {
            rule.resolved().map_or(Decision::Pass, Decision::Send)
        }
    }
}

fn supported(rule: &Binding, layer: Option<Modifier>) -> bool {
    cfg!(target_os = "macos") || rule.supports_layer(layer)
}

fn preview(rule: Option<&Binding>, profile: &str, layer: Option<Modifier>) -> Option<String> {
    let Some(rule) = rule else {
        return Some(String::new());
    };
    match resolve(rule, profile) {
        Decision::Send(s) if supported(rule, layer) => Some(labels::shortcut(&s)),
        Decision::Consume => Some(String::new()),
        Decision::Pass if rule.action == Action::Passthrough => Some(String::new()),
        _ => None,
    }
}

fn action_title<'a>(action: Action, key: &'a str, app: &str) -> &'a str {
    if !terminal(app) {
        return key;
    }
    match action {
        Action::CloseTab => "Close session",
        Action::Back => "Previous pane",
        Action::Forward => "Next pane",
        _ => key,
    }
}

fn visible(action: Action, app: &str) -> bool {
    use Action::*;
    match action {
        PreviousPane | NextPane | SplitVertical | SplitHorizontal => terminal(app),
        Back | Forward | Reload | Address | ZoomIn | ZoomOut | ResetZoom => !terminal(app),
        _ => true,
    }
}

fn conflict(shortcut: &Shortcut, layer: Option<Modifier>, locale: i32) -> String {
    let Some(held) = layer else {
        return String::new();
    };
    if cfg!(target_os = "macos") || shortcut.modifiers.contains(&held) {
        return String::new();
    }
    let mut combined = shortcut.clone();
    combined.modifiers.push(held);
    labels::text(locale, "Holding %@ would send %@.")
        .replacen("%@", labels::symbol(held), 1)
        .replacen("%@", &labels::shortcut(&combined), 1)
}

fn terminal(app: &str) -> bool {
    #[cfg(target_os = "macos")]
    return app == platform::keys::ITERM;
    #[cfg(not(target_os = "macos"))]
    {
        let _ = app;
        false
    }
}

fn title(locale: i32, binding: Option<&Binding>, app: &str) -> String {
    if let Some(name) = binding.and_then(|b| b.shortcut_name.as_deref()) {
        return name.into();
    }
    let action = binding.map_or(Action::Passthrough, |b| b.action);
    let key = ACTIONS.iter().find(|(a, _, _)| *a == action).unwrap().1;
    labels::text(locale, action_title(action, key, app))
        .trim_end_matches('…')
        .into()
}

fn is_wheel(control: Control) -> bool {
    matches!(
        control,
        Control::Middle | Control::TiltLeft | Control::TiltRight
    )
}

fn input_label(held: Modifier, button: &str) -> String {
    let key = if cfg!(target_os = "macos") {
        match held {
            Modifier::Control => "Control",
            Modifier::Option => "Option",
            Modifier::Shift => "Shift",
            Modifier::Command => "Command",
        }
    } else {
        labels::symbol(held)
    };
    format!("{key} + {button}")
}

pub(super) fn rows(
    mouse: &Mouse,
    controls: &[Control],
    app: &str,
    locale: i32,
) -> ModelRc<RuleRow> {
    let rules = mouse.profiles.get(app);
    let resolved = mouse.resolved_profile(app);
    let common = &mouse.profiles[COMMON];
    model(controls.iter().enumerate().map(|(index, &control)| {
        let label = control_title(mouse, control, locale);
        let assignment = |layer| {
            let slot = control.slot(layer);
            let own = rules.and_then(|p| p.get(&slot));
            let default = common.get(&slot);
            let inherited = own.is_none() && default.is_some() && app != COMMON;
            let mut action = title(locale, own.or(default), app);
            if inherited {
                action.insert_str(0, labels::text(locale, "Inherit · "));
            }
            let shortcut = preview(resolved.get(&slot), app, layer);
            (action, shortcut, inherited)
        };
        let (action, shortcut, inherited) = assignment(None);
        // Explicit pass-through cancels inheritance and must stay visible.
        let extra = model(
            labels::MODS
                .into_iter()
                .enumerate()
                .filter_map(|(index, held)| {
                    let slot = control.slot(Some(held));
                    if !common.contains_key(&slot) && rules.is_none_or(|p| !p.contains_key(&slot)) {
                        return None;
                    }
                    let (action, shortcut, inherited) = assignment(Some(held));
                    Some(HeldRule {
                        key: index as i32,
                        input: input_label(held, &label).into(),
                        action: action.into(),
                        unavailable: shortcut.is_none(),
                        shortcut: shortcut.unwrap_or_default().into(),
                        inherited,
                    })
                }),
        );
        let wheel = is_wheel(control);
        RuleRow {
            extra,
            label: label.into(),
            original: if mouse.control_names.contains_key(&control.to_string()) {
                labels::control(locale, control).into()
            } else {
                SharedString::new()
            },
            icon: match control {
                Control::TiltLeft => 0,
                Control::TiltRight => 1,
                Control::Middle => 2,
                _ => 3,
            },
            first: index == 0 || is_wheel(controls[index - 1]) != wheel,
            last: index + 1 == controls.len() || is_wheel(controls[index + 1]) != wheel,
            section: labels::text(locale, if wheel { "Wheel" } else { "Side buttons" }).into(),
            shortcut: shortcut
                .unwrap_or_else(|| labels::text(locale, "Unavailable").into())
                .into(),
            action: action.into(),
            inherited,
        }
    }))
}

fn control_title(mouse: &Mouse, control: Control, locale: i32) -> String {
    mouse
        .control_names
        .get(&control.to_string())
        .cloned()
        .unwrap_or_else(|| labels::control(locale, control))
}

pub(super) struct Edit {
    device: String,
    app: String,
    layer: Option<Modifier>,
    control: Option<Control>,
    original: Option<String>,
    choices: Vec<(Choice, String)>,
}

impl Editor {
    fn edit_target(&self) -> Result<&Edit> {
        self.edit
            .as_ref()
            .filter(|target| {
                self.device().is_some_and(|d| target.device == d.path)
                    && target.app == self.profile
                    && target.control.is_none_or(|c| self.controls.contains(&c))
            })
            .context("The selection changed. Reopen the editor.")
    }

    pub(super) fn open_sheet(
        &mut self,
        v: &View,
        kind: Sheet,
        index: i32,
        layer: Option<Modifier>,
    ) -> Result<()> {
        if kind == Sheet::Reload && !v.get_dirty() {
            return self.reload(v);
        }
        v.set_sheet_error("".into());
        v.set_draft("".into());
        if matches!(kind, Sheet::About | Sheet::Discard | Sheet::Reload) {
            v.set_sheet(kind);
            return Ok(());
        }
        let device = self.device().context("Choose a mouse")?;
        let locale = v.get_locale();
        let control = self.controls.get(index as usize).copied();
        let mouse = self.mouse();
        v.set_subject(
            match kind {
                Sheet::Mouse => device.name.clone(),
                Sheet::Remove => self.profile_title(&self.profile),
                Sheet::Actions | Sheet::Rename => {
                    let c = control.context("Choose a control")?;
                    if let Some(name) = mouse.control_names.get(&c.to_string()) {
                        v.set_draft(name.into());
                    }
                    let label = control_title(&mouse, c, locale);
                    if let Some(held) = layer {
                        input_label(held, &label)
                    } else {
                        label
                    }
                }
                _ => String::new(),
            }
            .into(),
        );
        let choices = if kind == Sheet::Actions {
            let control = control.context("Choose a control")?;
            v.set_edit_control(index);
            v.set_held_index(
                labels::MODS
                    .iter()
                    .position(|&m| Some(m) == layer)
                    .map_or(-1, |i| i as i32),
            );
            let own = mouse.profiles.get(&self.profile);
            let free = labels::MODS
                .into_iter()
                .enumerate()
                .filter_map(|(i, held)| {
                    let slot = control.slot(Some(held));
                    (!mouse.profiles[COMMON].contains_key(&slot)
                        && !own.is_some_and(|p| p.contains_key(&slot)))
                    .then_some(i as i32)
                });
            v.set_free_keys(model(free));
            self.choices(&mouse, control, layer, locale)
        } else {
            Vec::new()
        };
        self.edit = Some(Edit {
            device: device.path.clone(),
            app: self.profile.clone(),
            layer,
            control,
            original: None,
            choices,
        });
        if kind == Sheet::Actions {
            self.filter(v, "");
        }
        v.set_sheet(kind);
        Ok(())
    }

    fn choices(
        &self,
        mouse: &Mouse,
        control: Control,
        layer: Option<Modifier>,
        locale: i32,
    ) -> Vec<(Choice, String)> {
        let slot = control.slot(layer);
        let own = mouse.profiles.get(&self.profile).and_then(|p| p.get(&slot));
        let mut out = vec![];
        let mut add = |entry: Choice, aliases: &str| {
            let search = format!(
                "{} {} {} {}",
                entry.title, entry.group, entry.shortcut, aliases
            )
            .to_lowercase();
            out.push((entry, search));
        };
        let inherits = self.profile != COMMON && mouse.profiles[COMMON].contains_key(&slot);
        if layer.is_some() && !inherits && own.is_some() {
            add(
                Choice {
                    title: labels::text(locale, "Remove extra action").into(),
                    enabled: true,
                    ..Default::default()
                },
                "Remove extra action",
            );
        } else if self.profile != COMMON && (layer.is_none() || inherits) {
            let common = mouse.resolved_profile(COMMON);
            let rule = common.get(&slot);
            let reason = rule
                .and_then(Binding::resolved)
                .map(|s| conflict(&s, layer, locale))
                .unwrap_or_default();
            add(
                Choice {
                    title: labels::text(locale, "Use all apps setting").into(),
                    shortcut: preview(rule, &self.profile, layer)
                        .unwrap_or_else(|| labels::text(locale, "Unavailable").into())
                        .into(),
                    reason: reason.into(),
                    enabled: true,
                    selected: own.is_none(),
                    ..Default::default()
                },
                "Use all apps setting",
            );
        }
        let current = own
            .filter(|b| b.shortcut_name.is_none())
            .map(|b| match b.action {
                Action::Back if terminal(&self.profile) => Action::PreviousPane,
                Action::Forward if terminal(&self.profile) => Action::NextPane,
                other => other,
            });
        for (i, &(action, label, group)) in ACTIONS.iter().enumerate() {
            if !visible(action, &self.profile)
                || (layer.is_some() && !inherits && action == Action::Passthrough)
            {
                continue;
            }
            let selected = current == Some(action)
                || (own.is_none() && self.profile == COMMON && action == Action::Passthrough);
            let rule = own
                .filter(|_| selected && action == Action::Custom)
                .cloned()
                .unwrap_or_else(|| Binding::new(action));
            let (key, reason) = match resolve(&rule, &self.profile) {
                Decision::Send(s) => (labels::shortcut(&s), conflict(&s, layer, locale)),
                Decision::Pass if !matches!(action, Action::Passthrough | Action::Custom) => {
                    continue;
                }
                _ => (String::new(), String::new()),
            };
            let title = action_title(action, label, &self.profile);
            add(
                Choice {
                    index: (i + 1) as i32,
                    title: labels::text(locale, title).into(),
                    group: labels::text(locale, group).into(),
                    shortcut: key.into(),
                    enabled: action == Action::Custom || reason.is_empty(),
                    reason: reason.into(),
                    selected,
                    ..Default::default()
                },
                &search::terms(action, title, group, locale),
            );
            if action == Action::Custom
                && let Some(named) = mouse.shortcuts(&self.profile)
            {
                for (n, (name, shortcut)) in named.iter().enumerate() {
                    let reason = conflict(shortcut, layer, locale);
                    add(
                        Choice {
                            index: (ACTIONS.len() + 1 + n) as i32,
                            title: name.as_str().into(),
                            group: labels::text(locale, "My actions").into(),
                            shortcut: labels::shortcut(shortcut).into(),
                            enabled: reason.is_empty(),
                            reason: reason.into(),
                            selected: own.and_then(|b| b.shortcut_name.as_ref()) == Some(name),
                            named: true,
                        },
                        "My actions",
                    );
                }
            }
        }
        out
    }

    pub(super) fn filter(&self, v: &View, query: &str) {
        v.set_action_search(query.into());
        let query = query.trim().to_lowercase();
        let chord = search::chord(&query);
        let mut group = SharedString::new();
        let Some(target) = &self.edit else { return };
        v.set_draft_conflict(
            chord
                .as_ref()
                .map(|s| conflict(s, target.layer, v.get_locale()))
                .unwrap_or_default()
                .into(),
        );
        v.set_choices(model(target.choices.iter().filter_map(
            |(entry, search)| {
                // Hide incompatible presets until the user explicitly looks for one.
                if query.is_empty() && !entry.selected && !entry.named && !entry.enabled {
                    return None;
                }
                let found = match &chord {
                    Some(key) => {
                        search::chord(&entry.shortcut).as_ref() == Some(key)
                            || entry.title.to_lowercase() == query
                    }
                    None => search.contains(&query),
                };
                if !found {
                    return None;
                }
                let mut item = entry.clone();
                if item.group == group {
                    item.group = SharedString::new();
                } else {
                    group = item.group.clone();
                }
                Some(item)
            },
        )));
    }

    pub(super) fn create_shortcut(&mut self, v: &View, name: &str) -> Result<()> {
        let target = self.edit_target()?;
        target.control.context("Choose a control")?;
        let shortcut = search::chord(name);
        if let Some(s) = &shortcut {
            ensure!(
                conflict(s, target.layer, v.get_locale()).is_empty(),
                "Choose a shortcut that includes the held modifier."
            );
        }
        let has_key = shortcut.is_some();
        self.open_shortcut(v, None, shortcut);
        if !has_key && zbs_core::valid_name(name.trim()) {
            v.set_draft(name.trim().into());
        }
        Ok(())
    }

    fn open_shortcut(&mut self, v: &View, original: Option<String>, shortcut: Option<Shortcut>) {
        let held = self.edit.as_ref().and_then(|e| e.layer);
        let default = if cfg!(target_os = "macos") {
            Modifier::Command
        } else {
            held.unwrap_or(Modifier::Control)
        };
        let modifiers = shortcut
            .as_ref()
            .map_or(std::slice::from_ref(&default), |s| s.modifiers.as_slice());
        let checked = |m| {
            modifiers.contains(&m)
                || (!cfg!(target_os = "macos") && original.is_none() && held == Some(m))
        };
        v.set_editing_named(original.is_some());
        v.set_draft(original.as_deref().unwrap_or_default().into());
        v.set_ctrl(checked(Modifier::Control));
        v.set_alt(checked(Modifier::Option));
        v.set_shift(checked(Modifier::Shift));
        v.set_meta(checked(Modifier::Command));
        v.set_key_index(
            shortcut
                .and_then(|s| Shortcut::KEYS.iter().position(|&k| k == s.key))
                .map_or(-1, |i| i as i32),
        );
        self.edit.as_mut().unwrap().original = original;
        v.set_sheet(Sheet::Shortcut);
    }

    pub(super) fn choose(&mut self, v: &View, index: i32, edit: bool) -> Result<()> {
        let target = self.edit_target()?;
        let control = target.control.context("Choose a control")?;
        let layer = target.layer;
        let slot = control.slot(layer);
        let mut mouse = self.mouse();
        let value = if index == 0 || (index == 1 && self.profile == COMMON) {
            None
        } else if let Some(&(action, _, _)) = ACTIONS.get((index - 1) as usize) {
            if action == Action::Custom {
                let existing = mouse
                    .resolved_profile(&self.profile)
                    .get(&slot)
                    .and_then(|b| match resolve(b, &self.profile) {
                        Decision::Send(s) => Some(s),
                        _ => None,
                    });
                self.open_shortcut(v, None, existing);
                return Ok(());
            }
            let rule = Binding::new(action);
            ensure!(
                supported(&rule, layer),
                "Choose a shortcut that includes the held modifier."
            );
            Some(rule)
        } else {
            let n = (index as usize)
                .checked_sub(ACTIONS.len() + 1)
                .context("Choose an action")?;
            let (name, shortcut) = mouse
                .shortcuts(&self.profile)
                .and_then(|map| map.iter().nth(n))
                .context("Choose an action")?;
            if edit {
                self.open_shortcut(v, Some(name.clone()), Some(shortcut.clone()));
                return Ok(());
            }
            ensure!(
                supported(&Binding::custom(shortcut.clone()), layer),
                "Choose a shortcut that includes the held modifier."
            );
            Some(Binding::named(name))
        };
        let profile = mouse
            .profiles
            .get_mut(&self.profile)
            .context("Choose a profile")?;
        bind(profile, slot, value);
        self.change(v, mouse)?;
        v.set_sheet(Sheet::None);
        Ok(())
    }

    pub(super) fn accept(&mut self, v: &View) -> Result<()> {
        let kind = v.get_sheet();
        if kind == Sheet::Discard {
            return Ok(slint::quit_event_loop()?);
        }
        if kind == Sheet::Reload {
            self.reload(v)?;
        } else {
            let target = self.edit_target()?;
            let layer = target.layer;
            let name = v.get_draft();
            let name = name.trim();
            let mut mouse = self.mouse();
            match kind {
                Sheet::Add => self.add_profile(v, name)?,
                Sheet::Remove => {
                    mouse.remove_profile(&self.profile);
                    self.change(v, mouse)?;
                }
                Sheet::Rename => {
                    ensure!(
                        mouse.rename(
                            target.control.context("Choose a control")?,
                            (!name.is_empty()).then_some(name)
                        ),
                        "Enter a name without control characters."
                    );
                    self.change(v, mouse)?;
                }
                Sheet::Shortcut => {
                    let modifiers = [v.get_ctrl(), v.get_alt(), v.get_shift(), v.get_meta()]
                        .into_iter()
                        .zip(labels::MODS)
                        .filter_map(|(held, m)| held.then_some(m))
                        .collect::<Vec<_>>();
                    let key = Shortcut::KEYS
                        .get(v.get_key_index() as usize)
                        .context("Choose a key")?;
                    let shortcut = Shortcut::new(key, &modifiers);
                    let original = target.original.as_deref();
                    if !name.is_empty() || original.is_some() {
                        ensure!(
                            zbs_core::valid_name(name),
                            "Enter a name without control characters."
                        );
                        ensure!(
                            mouse.save_shortcut(&self.profile, name, shortcut.clone(), original),
                            "This profile already has an action with this name."
                        );
                    }
                    if original.is_none() {
                        let value = Binding::custom(shortcut);
                        ensure!(
                            supported(&value, layer),
                            "Choose a shortcut that includes the held modifier."
                        );
                        let slot = target.control.context("Choose a control")?.slot(layer);
                        let rule = if name.is_empty() {
                            value
                        } else {
                            Binding::named(name)
                        };
                        mouse
                            .profiles
                            .get_mut(&self.profile)
                            .unwrap()
                            .insert(slot, rule);
                    } else if !cfg!(target_os = "macos") {
                        for (slot, rule) in &mouse.profiles[&self.profile] {
                            if rule.shortcut_name.as_deref() == Some(name)
                                && let Some((held, _)) = slot.split_once('+')
                            {
                                ensure!(
                                    shortcut.modifiers.iter().any(|m| m.name() == held),
                                    "Choose a shortcut that includes the held modifier."
                                );
                            }
                        }
                    }
                    self.change(v, mouse)?;
                }
                Sheet::Delete => {
                    ensure!(
                        mouse.remove_shortcut(
                            &self.profile,
                            target.original.as_deref().context("Choose an action")?
                        ),
                        "Choose an action"
                    );
                    self.change(v, mouse)?;
                }
                _ => return Ok(()),
            }
        }
        v.set_sheet(Sheet::None);
        Ok(())
    }
}

fn bind(profile: &mut Profile, slot: String, value: Option<Binding>) {
    if let Some(rule) = value {
        profile.insert(slot, rule);
    } else {
        profile.remove(&slot);
    }
}
