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
pub enum Decision {
    Pass,
    Consume,
    Send(Shortcut),
}

#[derive(Debug)]
struct Tilt {
    control: Control,
    layer: Option<Modifier>,
    decision: Decision,
    at: Duration,
}

/// Owned by one input stream. Drop on disconnect. A release belongs to
/// the original press even if focus or the mapping changed in between.
#[derive(Default)]
pub struct Router {
    consumed: HashSet<Control>,
    last_tilt: Option<Tilt>,
}

impl Router {
    pub const REPEAT_INTERVAL: Duration = Duration::from_millis(160);

    pub fn route(
        &mut self,
        control: Control,
        phase: Phase,
        layer: Option<Modifier>,
        binding: Option<&Binding>,
        now: Duration,
        deliver: impl FnOnce(&Shortcut) -> bool,
    ) -> Decision {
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
        let Some(binding) = binding else {
            return Decision::Pass;
        };
        let decision = match binding.action {
            Action::Passthrough => return Decision::Pass,
            Action::Disabled => Decision::Consume,
            _ => {
                let Some(shortcut) = binding.resolved() else {
                    return Decision::Pass;
                };
                if layer.is_some_and(|m| !shortcut.modifiers.contains(&m)) {
                    return Decision::Pass;
                }
                Decision::Send(shortcut)
            }
        };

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
