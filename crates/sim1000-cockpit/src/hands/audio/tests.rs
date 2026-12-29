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
    let mut heard = Vec::new();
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
                assert_eq!(one, other, "{key:?}");
                assert!(!heard.contains(&one), "{key:?}");
                heard.push(one);
            }
            other => {
                assert_eq!(other, [None, None], "{key:?}");
                assert!(control.number() < 128 || ABSENT.contains(&key), "{key:?}");
            }
        }
    }
    // Two for the microphones and two for the receivers, the auxiliary pair, two to navigate by, three places, three
    // sources, and the speaker, both of the markers, the recorder and the squelch.
    assert_eq!(heard.len(), 2 + 2 + 2 + 2 + 3 + 3 + 5);
    assert_eq!(moved(Control::Key(Named::MicCom2), Movement::Press), {
        let talk = Key::Talk(Which::Second);
        Some(Act::Audio(Hand::Press(talk)))
    });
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
