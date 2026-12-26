// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use cockpit_link::Key;

use super::*;

fn moved(place: Place, control: Control, movement: Movement) -> Option<Hand> {
    hand(&cockpit_link::Hand {
        place,
        control,
        movement,
    })
}

#[test]
fn a_softkey_works_on_its_own_display_when_it_is_pressed() {
    for (place, on) in [
        (Place::LEFT, Display::Flight),
        (Place::RIGHT, Display::MultiFunction),
    ] {
        for slot in 1..=12 {
            let softkey = Control::Softkey(slot);
            let act = Act::Softkey(slot);
            assert_eq!(
                moved(place, softkey, Movement::Press),
                Some(Hand { on, act })
            );
            assert_eq!(moved(place, softkey, Movement::Release), None);
            assert_eq!(moved(place, softkey, Movement::Held), None);
        }
    }
    for elsewhere in [Place::AUDIO, Place::MODES, Place(99)] {
        assert_eq!(moved(elsewhere, Control::Softkey(1), Movement::Press), None);
    }
}

/// [2: SYS-027]
#[test]
fn the_large_ring_of_the_setting_knob_turns_the_setting() {
    let turned = |ring, clicks| {
        let knob = Control::Knob(TwoRings::SettingAndCourse, ring);
        moved(Place::LEFT, knob, Movement::Turn(clicks)).map(|hand| hand.act)
    };
    for (clicks, act) in [(1, 1), (-3, -3), (300, 127), (-300, -128)] {
        let act = Act::AltimeterSetting(act);
        assert_eq!(turned(Ring::Large, clicks), Some(act));
    }
    // The small ring is for the course, which the deck does not have yet.
    assert_eq!(turned(Ring::Small, 1), None);
}

#[test]
fn a_control_without_work_does_nothing() {
    for control in [
        Control::Key(Key::DirectTo),
        Control::Knob(TwoRings::Pages, Ring::Large),
        Control::Other(999),
    ] {
        for movement in [Movement::Press, Movement::Turn(1)] {
            assert_eq!(moved(Place::LEFT, control, movement), None);
        }
    }
}
