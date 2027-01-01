use crate::{Action, Binding, Control, Modifier, Shortcut};
use std::{collections::HashSet, time::Duration};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Down,
    Up,
    Drag,
    Scroll,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decision<T = Shortcut> {
    Pass,
    Consume,
    Send(T),
}

#[derive(Clone, Debug)]
struct Tilt<T> {
    control: Control,
    layer: Option<Modifier>,
    decision: Decision<T>,
    at: Duration,
}

/// Owned by one input stream. Drop on disconnect. A release belongs to
/// the original press even if focus or the mapping changed in between.
#[derive(Clone)]
pub struct Router<T = Shortcut> {
    consumed: HashSet<Control>,
    last_tilt: Option<Tilt<T>>,
}

impl<T> Default for Router<T> {
    fn default() -> Self {
        Self {
            consumed: HashSet::new(),
            last_tilt: None,
        }
    }
}

impl Router {
    pub fn route(
        &mut self,
        control: Control,
        phase: Phase,
        layer: Option<Modifier>,
        binding: Option<&Binding>,
        now: Duration,
        deliver: impl FnOnce(&Shortcut) -> bool,
    ) -> Decision {
        let decision = match binding {
            None => Decision::Pass,
            Some(b) if b.action == Action::Disabled => Decision::Consume,
            Some(b) => b
                .resolved()
                .filter(|s| layer.is_none_or(|m| s.modifiers.contains(&m)))
                .map_or(Decision::Pass, Decision::Send),
        };
        self.route_resolved(control, phase, layer, decision, now, deliver)
    }
}

impl<T: Clone + Eq> Router<T> {
    pub const REPEAT_INTERVAL: Duration = Duration::from_millis(160);

    /// The platform resolves its key combination first. Quartz can supply
    /// an exact set of flags, while evdev and SendInput retain held modifiers.
    pub fn route_resolved(
        &mut self,
        control: Control,
        phase: Phase,
        layer: Option<Modifier>,
        decision: Decision<T>,
        now: Duration,
        deliver: impl FnOnce(&T) -> bool,
    ) -> Decision<T> {
        match phase {
            Phase::Up => {
                return if self.consumed.remove(&control) {
                    Decision::Consume
                } else {
                    Decision::Pass
                };
            }
            Phase::Drag => {
                return if self.consumed.contains(&control) {
                    Decision::Consume
                } else {
                    Decision::Pass
                };
            }
            Phase::Down => {
                self.consumed.remove(&control);
            }
            Phase::Scroll => {}
        }
        if matches!(control, Control::Extra(n) if !(6..=32).contains(&n)) {
            return Decision::Pass;
        }
        let previous = if phase == Phase::Scroll {
            self.last_tilt.take()
        } else {
            None
        };
        if decision == Decision::Pass {
            return Decision::Pass;
        }

        if let Some(tilt) = previous
            && tilt.control == control
            && tilt.layer == layer
            && tilt.decision == decision
            && now
                .checked_sub(tilt.at)
                .is_some_and(|d| d < Self::REPEAT_INTERVAL)
        {
            self.last_tilt = Some(Tilt { at: now, ..tilt });
            return Decision::Consume;
        }
        if let Decision::Send(shortcut) = &decision
            && !deliver(shortcut)
        {
            return Decision::Pass;
        }
        if phase == Phase::Scroll {
            self.last_tilt = Some(Tilt {
                control,
                layer,
                decision: decision.clone(),
                at: now,
            });
        } else {
            self.consumed.insert(control);
        }
        decision
    }
}
