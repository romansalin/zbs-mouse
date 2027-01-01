use objc2_app_kit::NSEvent;
use objc2_core_graphics::{
    CGEvent, CGEventField as Field, CGEventFlags as Flags, CGEventType as Type,
};
use zbs_core::{Control, Modifier, Phase};

pub const MASK: u64 = (1 << Type::OtherMouseDown.0)
    | (1 << Type::OtherMouseUp.0)
    | (1 << Type::OtherMouseDragged.0)
    | (1 << Type::ScrollWheel.0);

// Quartz currently carries the IORegistry sender here. This field is undocumented.
// Never attribute an event to a mouse by elimination, even with one connected.
pub fn sender(event: &CGEvent) -> Option<u64> {
    let id = CGEvent::integer_value_field(Some(event), Field(87)) as u64;
    (id != 0).then_some(id)
}

pub fn flag(m: Modifier) -> Flags {
    match m {
        Modifier::Control => Flags::MaskControl,
        Modifier::Option => Flags::MaskAlternate,
        Modifier::Shift => Flags::MaskShift,
        Modifier::Command => Flags::MaskCommand,
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Input {
    pub control: Control,
    pub phase: Phase,
    pub layer: Option<Modifier>,
}

fn delta(event: &CGEvent, fields: [Field; 3]) -> f64 {
    fields
        .into_iter()
        .map(|field| CGEvent::double_value_field(Some(event), field))
        .find(|v| *v != 0.0)
        .unwrap_or_default()
}

fn tilt(event: &CGEvent, reversed: bool) -> Option<Control> {
    if [
        Field::ScrollWheelEventIsContinuous,
        Field::ScrollWheelEventScrollPhase,
        Field::ScrollWheelEventMomentumPhase,
    ]
    .iter()
    .any(|&f| CGEvent::integer_value_field(Some(event), f) != 0)
    {
        return None;
    }
    let vertical = delta(
        event,
        [
            Field::ScrollWheelEventDeltaAxis1,
            Field::ScrollWheelEventFixedPtDeltaAxis1,
            Field::ScrollWheelEventPointDeltaAxis1,
        ],
    );
    let horizontal = delta(
        event,
        [
            Field::ScrollWheelEventDeltaAxis2,
            Field::ScrollWheelEventFixedPtDeltaAxis2,
            Field::ScrollWheelEventPointDeltaAxis2,
        ],
    );
    if vertical != 0.0 || horizontal == 0.0 || !horizontal.is_finite() {
        return None;
    }
    let natural =
        NSEvent::eventWithCGEvent(event).is_some_and(|e| e.isDirectionInvertedFromDevice());
    Some(Control::tilt(horizontal < 0.0, natural ^ reversed))
}

impl Input {
    pub fn decode(event: &CGEvent, reversed: bool) -> Option<Self> {
        let phase = match CGEvent::r#type(Some(event)) {
            Type::OtherMouseDown => Phase::Down,
            Type::OtherMouseUp => Phase::Up,
            Type::OtherMouseDragged => Phase::Drag,
            Type::ScrollWheel => Phase::Scroll,
            _ => return None,
        };
        let flags = CGEvent::flags(Some(event));
        let mut held = Modifier::ALL
            .into_iter()
            .filter(|m| flags.contains(flag(*m)));
        let mut layer = held.next();
        if held.next().is_some() {
            if !matches!(phase, Phase::Drag | Phase::Up) {
                return None;
            }
            layer = None;
        }
        let control = if phase == Phase::Scroll {
            tilt(event, reversed)?
        } else {
            let number = CGEvent::integer_value_field(Some(event), Field::MouseEventButtonNumber);
            Control::button(u8::try_from(number).ok()?.checked_add(1)?)?
        };
        Some(Self {
            control,
            phase,
            layer,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quartz_synthetic_buttons_are_decoded_without_posting() {
        let e = CGEvent::new(None).unwrap();
        assert_eq!(sender(&e), None);
        CGEvent::set_type(Some(&e), Type::OtherMouseDown);
        CGEvent::set_flags(Some(&e), Flags::MaskCommand);
        for n in -1..34 {
            CGEvent::set_integer_value_field(Some(&e), Field::MouseEventButtonNumber, n);
            assert_eq!(
                Input::decode(&e, false),
                Control::button((n + 1) as u8).map(|control| Input {
                    control,
                    phase: Phase::Down,
                    layer: Some(Modifier::Command)
                })
            );
        }
        CGEvent::set_integer_value_field(Some(&e), Field::MouseEventButtonNumber, 3);
        CGEvent::set_flags(Some(&e), Flags::MaskShift | Flags::MaskAlternate);
        assert!(Input::decode(&e, false).is_none());
        CGEvent::set_type(Some(&e), Type::OtherMouseUp);
        assert_eq!(Input::decode(&e, false).unwrap().phase, Phase::Up);
        assert_eq!(
            MASK & (1 << Type::KeyDown.0 | 1 << Type::KeyUp.0 | 1 << Type::FlagsChanged.0),
            0
        );
    }

    #[test]
    fn only_discrete_horizontal_motion_is_tilt() {
        let e = CGEvent::new(None).unwrap();
        CGEvent::set_type(Some(&e), Type::ScrollWheel);
        CGEvent::set_flags(Some(&e), Flags::empty());
        CGEvent::set_double_value_field(Some(&e), Field::ScrollWheelEventPointDeltaAxis2, 1.0);
        let normal = Input::decode(&e, false).unwrap();
        let reversed = Input::decode(&e, true).unwrap();
        assert_ne!(normal.control, reversed.control);
        for f in [
            Field::ScrollWheelEventIsContinuous,
            Field::ScrollWheelEventScrollPhase,
            Field::ScrollWheelEventMomentumPhase,
            Field::ScrollWheelEventDeltaAxis1,
        ] {
            CGEvent::set_integer_value_field(Some(&e), f, 1);
            assert!(Input::decode(&e, false).is_none());
            CGEvent::set_integer_value_field(Some(&e), f, 0);
        }
    }
}
