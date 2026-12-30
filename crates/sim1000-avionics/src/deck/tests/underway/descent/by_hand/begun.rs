// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! How long a descent counts that the crew has begun at once.

use super::*;

/// A tenth of a degree steeper in the box, and back to the page.
const ONE_STEP_DOWN: [Act; 4] = [PROFILE, LargeFms(1), SmallFms(-1), PushFms];

/// A direct course to the same waypoint has the usual way down, whatever was chosen before.
///
/// [2: VNV-110]
#[test]
fn a_direct_course_ends_what_the_crew_has_chosen_for_the_path() {
    for on in [Display::Flight, Display::MultiFunction] {
        for begun in [true, false] {
            let mut flight = far();
            if begun {
                flight.hands(&[DOWN, Enter]);
                assert!(matches!(flight.figures().until, Until::Bottom(_)));
            } else {
                flight.hands(&[PROFILE, LargeFms(1), SmallFms(-5), PushFms]);
                near(flight.figures().angle_deg, -3.0, 1e-6);
            }
            flight.work_on(on, &[Act::DirectTo, Enter, Enter]);
            let figures = flight.figures();
            assert_eq!(figures.target.unwrap().1, Feet(3_000.0));
            near(figures.angle_deg, -2.5, 1e-6);
            assert!(matches!(figures.until, Until::Top(_)), "{figures:?}");
        }
    }
}

/// The descent that was begun led to the altitude of then. An angle that was chosen is one for every altitude.
///
/// [2: VNV-110]
#[test]
fn another_altitude_ends_the_descent_that_was_begun() {
    let mut flight = far();
    flight.hands(&[DOWN, Enter]);
    // It goes on while nothing changes.
    let _half = flight.told_at(10.0, 4_000.0);
    assert!(matches!(flight.figures().until, Until::Bottom(_)));
    let _back = flight.told_at(20.0, 5_000.0);
    flight.set_altitude(1, at(4_000.0));
    let figures = flight.figures();
    assert_eq!(figures.target.unwrap().1, Feet(4_000.0));
    near(figures.angle_deg, -2.5, 1e-6);
    assert!(matches!(figures.until, Until::Top(_)), "{figures:?}");
    flight.hands(&[PROFILE, LargeFms(1), SmallFms(-5)]);
    flight.set_altitude(1, at(3_000.0));
    near(flight.figures().angle_deg, -3.0, 1e-6);
}

/// The aircraft has stayed too high for ONE, so that TWO is led down to. An altitude at ONE that can be reached has the
/// usual path again.
///
/// [2: VNV-110]
#[test]
fn a_descent_that_was_left_does_not_come_back() {
    for is_changed in [false, true] {
        let mut flight = far();
        flight.set_altitude(2, at(1_000.0));
        flight.hands(&[DOWN, Enter]);
        assert!(matches!(flight.figures().until, Until::Bottom(_)));
        if is_changed {
            flight.hands(&ONE_STEP_DOWN);
            near(flight.figures().angle_deg, -1.0, 1e-6);
        }
        let _near = flight.told_at(2.0, 5_000.0);
        assert_eq!(flight.figures().target.unwrap().1, Feet(1_000.0));
        flight.set_altitude(1, at(4_500.0));
        let figures = flight.figures();
        assert_eq!(figures.target.unwrap().1, Feet(4_500.0));
        near(figures.angle_deg, -2.5, 1e-6);
    }
}

/// The crew goes down to TWO past the altitude at ONE, and a click on the angle changes nothing of that. Another
/// altitude at TWO ends it, so that ONE is led down to again.
///
/// [2: VNV-110]
#[test]
fn another_altitude_ends_a_descent_whose_angle_was_changed() {
    for is_changed in [false, true] {
        let mut flight = far();
        flight.set_altitude(2, at(1_000.0));
        flight.put_cursor_on("TWO");
        flight.hands(&[DOWN, Enter]);
        if is_changed {
            flight.hands(&ONE_STEP_DOWN);
        }
        assert_eq!(flight.figures().target.unwrap().1, Feet(1_000.0));
        flight.set_altitude(2, at(2_000.0));
        let figures = flight.figures();
        assert_eq!(figures.target.unwrap().1, Feet(3_000.0), "{is_changed}");
        near(figures.angle_deg, -2.5, 1e-6);
    }
}

/// An angle that the crew chooses while it goes down takes the place of the descent that was begun.
///
/// [2: VNV-110 normal]
#[test]
fn an_angle_that_is_chosen_afterwards_stays() {
    let mut flight = far();
    flight.hands(&[DOWN, Enter]);
    // From 0.94 degrees.
    flight.hands(&[PROFILE, LargeFms(1), SmallFms(-5), PushFms]);
    near(flight.figures().angle_deg, -1.4, 1e-6);
    flight.set_altitude(1, at(4_000.0));
    near(flight.figures().angle_deg, -1.4, 1e-6);
}

/// Both displays confirm in the same step: the one a direct course to ONE, and then the other that the crew goes down
/// at once.
///
/// [2: VNV-110 limit]
#[test]
fn a_descent_that_is_begun_after_a_direct_course_counts() {
    let mut flight = far();
    flight.work(&[Act::DirectTo, Enter]);
    flight.hands(&[DOWN]);
    assert!(flight.asked().is_some());
    flight.give(&[Display::Flight, Display::MultiFunction].map(|on| Hand { on, act: Enter }));
    let active = flight.deck.navigation().active().unwrap();
    assert!(active.direct().is_some());
    let figures = flight.figures();
    assert!(matches!(figures.until, Until::Bottom(_)), "{figures:?}");
}
