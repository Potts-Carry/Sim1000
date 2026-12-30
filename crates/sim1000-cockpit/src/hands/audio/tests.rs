// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use cockpit_link::Place;

use super::*;
use crate::hand;

fn moved(control: Control, movement: Movement) -> Option<Act> {
    let place = Place::AUDIO;
    let moved = cockpit_link::Hand {
        place,
        control,
        movement,
    };
    hand(&moved).map(|hand| hand.act)
}

/// The keys that this panel has not.
const ABSENT: [Named; 5] = [
    Named::HearCom3,
    Named::HearDme,
    Named::HearAdf,
    Named::Address,
    Named::ComSwap,
];

/// What each name of the cockpit is on the panel.
const KEYS: [(Named, Key); 19] = [
    (Named::MicCom1, Key::Talk(Which::First)),
    (Named::MicCom2, Key::Talk(Which::Second)),
    (Named::MicCom3, Key::TalkAuxiliary),
    (Named::HearCom1, Key::HearCom(Which::First)),
    (Named::HearCom2, Key::HearCom(Which::Second)),
    (Named::HearAuxiliary, Key::HearAuxiliary),
    (Named::HearNav1, Key::HearNav(Which::First)),
    (Named::HearNav2, Key::HearNav(Which::Second)),
    (Named::IntercomPilot, Key::Intercom(Position::Pilot)),
    (Named::IntercomCopilot, Key::Intercom(Position::Copilot)),
    (
        Named::IntercomPassengers,
        Key::Intercom(Position::Passengers),
    ),
    (Named::Telephone, Key::Extra(Extra::Telephone)),
    (Named::Music1, Key::Extra(Extra::Music1)),
    (Named::Music2, Key::Extra(Extra::Music2)),
    (Named::Speaker, Key::Speaker),
    (Named::Marker, Key::Marker),
    (Named::MarkerSensitivity, Key::Sensitivity),
    (Named::Play, Key::Play),
    (Named::Squelch, Key::ManualSquelch),
];

/// Each key of the panel does one thing when it is pressed and says when it is let go; how long it was held by the
/// simulator's word does not matter.
#[test]
fn each_key_of_the_panel_is_heard_pressed_and_let_go() {
    let numbers = 0..=u16::from(u8::MAX);
    let keys = numbers
        .map(Control::of)
        .filter_map(|control| match control {
            Control::Key(key) => Some(key),
            _ => None,
        });
    let mut heard = 0;
    for key in keys {
        let control = Control::Key(key);
        assert_eq!(moved(control, Movement::Held), None, "{key:?}");
        assert_eq!(moved(control, Movement::Turn(1)), None, "{key:?}");
        let does = [Movement::Press, Movement::Release].map(|movement| moved(control, movement));
        match does {
            [Some(Act::DisplayBackup), None] => assert_eq!(key, Named::Backup),
            [
                Some(Act::Audio(Hand::Press(one))),
                Some(Act::Audio(Hand::Release(other))),
            ] => {
                let its = KEYS.iter().find(|(named, _)| *named == key);
                assert_eq!(its.map(|(_, its)| *its), Some(one), "{key:?}");
                assert_eq!(one, other, "{key:?}");
                heard += 1;
            }
            other => {
                assert_eq!(other, [None, None], "{key:?}");
                assert!(control.number() < 128 || ABSENT.contains(&key), "{key:?}");
            }
        }
    }
    assert_eq!(heard, KEYS.len());
}

#[test]
fn both_rings_of_its_knob_turn_and_it_can_be_pushed() {
    let knob = |ring| Control::Knob(TwoRings::Audio, ring);
    for (ring, movement, does) in [
        (Ring::Large, Movement::Turn(-2), Hand::Large(-2)),
        (Ring::Small, Movement::Turn(300), Hand::Small(127)),
        (Ring::Large, Movement::Press, Hand::Push),
        (Ring::Small, Movement::Press, Hand::Push),
    ] {
        assert_eq!(moved(knob(ring), movement), Some(Act::Audio(does)));
    }
    assert_eq!(moved(knob(Ring::Small), Movement::Release), None);
    assert_eq!(
        moved(Control::Knob(TwoRings::Pages, Ring::Small), Movement::Press),
        None
    );
}
