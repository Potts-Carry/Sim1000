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

/// It works when it is pressed, and only where it is built in.
#[test]
fn the_red_key_of_the_audio_panel_puts_the_displays_into_reversion() {
    let red = Control::Key(Key::Backup);
    let pressed = moved(Place::AUDIO, red, Movement::Press);
    assert_eq!(pressed.map(|hand| hand.act), Some(Act::DisplayBackup));
    for movement in [Movement::Release, Movement::Held, Movement::Turn(1)] {
        assert_eq!(moved(Place::AUDIO, red, movement), None);
    }
    for place in [Place::LEFT, Place::RIGHT] {
        assert_eq!(moved(place, red, Movement::Press), None);
    }
}

/// [2: SYS-027] [2: SYS-028] [2: SYS-029]
#[test]
fn the_rings_of_the_setting_knob_turn_the_setting_and_the_course() {
    let turned = |ring, clicks| {
        let knob = Control::Knob(TwoRings::SettingAndCourse, ring);
        moved(Place::LEFT, knob, Movement::Turn(clicks)).map(|hand| hand.act)
    };
    for (clicks, act) in [(1, 1), (-3, -3), (300, 127), (-300, -128)] {
        let act = Act::AltimeterSetting(act);
        assert_eq!(turned(Ring::Large, clicks), Some(act));
    }
    let course = Act::SelectedCourse(-3);
    assert_eq!(turned(Ring::Small, -3), Some(course));
    for ring in [Ring::Large, Ring::Small] {
        let knob = Control::Knob(TwoRings::SettingAndCourse, ring);
        let pushed = moved(Place::RIGHT, knob, Movement::Press);
        let on = Display::MultiFunction;
        let act = Act::PushCourse;
        assert_eq!(pushed, Some(Hand { on, act }));
    }
}

/// [2: SYS-023, SYS-024]
#[test]
fn the_knob_of_the_heading_turns_and_can_be_pushed_on_either_display() {
    for (place, on) in [
        (Place::LEFT, Display::Flight),
        (Place::RIGHT, Display::MultiFunction),
    ] {
        let does = |movement| {
            moved(place, Control::Key(Key::Heading), movement).map(|hand| (hand.on, hand.act))
        };
        assert_eq!(
            does(Movement::Turn(-3)),
            Some((on, Act::SelectedHeading(-3)))
        );
        assert_eq!(does(Movement::Press), Some((on, Act::PushHeading)));
        assert_eq!(does(Movement::Release), None);
    }
}

/// [2: SYS-048]
#[test]
fn both_rings_of_the_knob_for_the_pages_are_heard() {
    let turned = |ring| {
        let knob = Control::Knob(TwoRings::Pages, ring);
        moved(Place::RIGHT, knob, Movement::Turn(-2)).map(|hand| (hand.on, hand.act))
    };
    let on = Display::MultiFunction;
    assert_eq!(turned(Ring::Large), Some((on, Act::LargeFms(-2))));
    assert_eq!(turned(Ring::Small), Some((on, Act::SmallFms(-2))));
}

/// [2: SYS-020] [2: SYS-021] [2: SYS-022] [2: SYS-030] [2: SYS-031] [2: SYS-033]
#[test]
fn the_knobs_and_keys_of_the_radios_are_heard_on_both_displays() {
    for (place, on) in [
        (Place::LEFT, Display::Flight),
        (Place::RIGHT, Display::MultiFunction),
    ] {
        for (knob, key, kind) in [
            (TwoRings::Com, Key::ComTransfer, Kind::Com),
            (TwoRings::Nav, Key::NavTransfer, Kind::Nav),
        ] {
            let large = Control::Knob(knob, Ring::Large);
            let small = Control::Knob(knob, Ring::Small);
            let key = Control::Key(key);
            for (control, movement, does) in [
                (large, Movement::Turn(-2), tuning::Hand::Large(kind, -2)),
                (small, Movement::Turn(300), tuning::Hand::Small(kind, 127)),
                (small, Movement::Press, tuning::Hand::Push(kind)),
                (key, Movement::Press, tuning::Hand::Press(kind)),
                (key, Movement::Release, tuning::Hand::Release(kind)),
            ] {
                let act = Act::Radios(does);
                assert_eq!(moved(place, control, movement), Some(Hand { on, act }));
            }
            let volume = Control::Key(match kind {
                Kind::Com => Key::ComVolume,
                Kind::Nav => Key::NavVolume,
            });
            for (movement, does) in [
                (Movement::Turn(-3), Some(tuning::Hand::Volume(kind, -3))),
                (Movement::Press, Some(tuning::Hand::PushVolume(kind))),
                (Movement::Release, None),
            ] {
                let act = does.map(Act::Radios);
                assert_eq!(
                    moved(place, volume, movement),
                    act.map(|act| Hand { on, act })
                );
            }
            assert_eq!(moved(place, key, Movement::Turn(1)), None);
            // The deck has a clock of its own for that.
            assert_eq!(moved(place, key, Movement::Held), None);
            assert_eq!(moved(place, small, Movement::Release), None);
        }
    }
}

/// [2: SYS-038] [2: SYS-039] [2: SYS-041] [2: SYS-043] [2: SYS-044]
#[test]
fn the_keys_beside_the_knob_for_the_pages_and_its_push_are_heard_on_both_displays() {
    for (place, on) in [
        (Place::LEFT, Display::Flight),
        (Place::RIGHT, Display::MultiFunction),
    ] {
        for (control, press, release) in [
            (Control::Key(Key::Enter), Act::Enter, None),
            (Control::Key(Key::Menu), Act::Menu, None),
            (Control::Key(Key::FlightPlan), Act::FlightPlan, None),
            (Control::Key(Key::DirectTo), Act::DirectTo, None),
            (Control::Key(Key::Procedures), Act::Procedures, None),
            (
                Control::Key(Key::Clear),
                Act::Clear,
                Some(Act::ClearReleased),
            ),
            (
                Control::Knob(TwoRings::Pages, Ring::Small),
                Act::PushFms,
                None,
            ),
        ] {
            let does = |movement| moved(place, control, movement);
            assert_eq!(does(Movement::Press), Some(Hand { on, act: press }));
            assert_eq!(does(Movement::Release), release.map(|act| Hand { on, act }));
            assert_eq!(does(Movement::Held), None);
        }
    }
}

/// Each works on both displays when it is pressed. That it is held says nothing more.
#[test]
fn the_keys_for_the_autopilot_are_heard_on_both_displays() {
    let keys = [
        (Key::Autopilot, AutopilotKey::Autopilot),
        (Key::Director, AutopilotKey::Director),
        (Key::HeadingMode, AutopilotKey::Heading),
        (Key::AltitudeMode, AutopilotKey::Altitude),
        (Key::NavMode, AutopilotKey::Navigation),
        (Key::VerticalNavMode, AutopilotKey::VerticalNavigation),
        (Key::ApproachMode, AutopilotKey::Approach),
        (Key::BackCourseMode, AutopilotKey::BackCourse),
        (Key::VerticalSpeedMode, AutopilotKey::VerticalSpeed),
        (Key::NoseUp, AutopilotKey::NoseUp),
        (Key::AirspeedMode, AutopilotKey::LevelChange),
        (Key::NoseDown, AutopilotKey::NoseDown),
    ];
    assert_eq!(keys.map(|(_, key)| key), AutopilotKey::ALL);
    for (key, does) in keys {
        let key = Control::Key(key);
        for (place, on) in [
            (Place::LEFT, Display::Flight),
            (Place::RIGHT, Display::MultiFunction),
        ] {
            let act = Act::Autopilot(does);
            assert_eq!(moved(place, key, Movement::Press), Some(Hand { on, act }));
            for movement in [Movement::Release, Movement::Held, Movement::Turn(1)] {
                assert_eq!(moved(place, key, movement), None, "{does:?}");
            }
        }
        assert_eq!(moved(Place::AUDIO, key, Movement::Press), None);
    }
    // A key that this bezel has not.
    for other in [Key::Level, Key::YawDamper, Key::TrackMode] {
        assert_eq!(
            moved(Place::LEFT, Control::Key(other), Movement::Press),
            None
        );
    }
}

#[test]
fn a_control_without_work_does_nothing() {
    for control in [
        Control::Knob(TwoRings::Left, Ring::Large),
        Control::Other(999),
    ] {
        for movement in [Movement::Press, Movement::Turn(1)] {
            assert_eq!(moved(Place::LEFT, control, movement), None);
        }
    }
}

#[test]
fn the_joystick_works_the_map_of_its_display() {
    let stick = Control::Key(Key::Stick);
    for (place, on) in [
        (Place::LEFT, Display::Flight),
        (Place::RIGHT, Display::MultiFunction),
    ] {
        for (clicks, near) in [(1, 1), (-3, -3), (999, 127), (-999, -128)] {
            let act = Act::Range(near);
            let hand = moved(place, stick, Movement::Turn(clicks));
            assert_eq!(hand, Some(Hand { on, act }));
        }
        let sides = [
            (Direction::Up, [0, 1]),
            (Direction::UpRight, [1, 1]),
            (Direction::Right, [1, 0]),
            (Direction::DownRight, [1, -1]),
            (Direction::Down, [0, -1]),
            (Direction::DownLeft, [-1, -1]),
            (Direction::Left, [-1, 0]),
            (Direction::UpLeft, [-1, 1]),
        ];
        let tilts = sides.map(|(side, [right, up])| {
            let act = Act::TiltStick(Toward { right, up });
            (Movement::Tilt(side), act)
        });
        let pushes = [
            (Movement::Press, Act::PushStick),
            (Movement::Release, Act::ReleaseStick),
        ];
        for (movement, act) in tilts.into_iter().chain(pushes) {
            assert_eq!(moved(place, stick, movement), Some(Hand { on, act }));
        }
        assert_eq!(moved(place, stick, Movement::Held), None);
    }
}

/// [2: SYS-049]
#[test]
fn both_rings_of_the_altitude_knob_turn_on_either_display() {
    for (place, on) in [
        (Place::LEFT, Display::Flight),
        (Place::RIGHT, Display::MultiFunction),
    ] {
        let does = |ring, movement| {
            let knob = Control::Knob(TwoRings::Altitude, ring);
            moved(place, knob, movement).map(|hand| (hand.on, hand.act))
        };
        let turned = [Ring::Large, Ring::Small].map(|ring| does(ring, Movement::Turn(-3)));
        let acts = [Act::LargeAltitude(-3), Act::SmallAltitude(-3)];
        assert_eq!(turned, acts.map(|act| Some((on, act))));
        assert_eq!(does(Ring::Small, Movement::Press), None);
    }
}
