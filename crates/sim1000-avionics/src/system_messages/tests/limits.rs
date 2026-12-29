// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

/// [2: ANN-095 limit] [2: ANN-102 limit]
#[test]
fn a_key_for_talking_is_stuck_after_35_seconds() {
    for (first, which) in [(true, Which::First), (false, Which::Second)] {
        let mut aircraft = Aircraft::new();
        aircraft.talks = [first, !first];
        aircraft.go(35);
        assert_eq!(aircraft.told(), []);
        aircraft.go(1);
        assert_eq!(aircraft.told(), [About::KeyStuck(which)]);
        // One that comes back in time begins anew.
        let mut aircraft = Aircraft::new();
        for _ in 0..3 {
            aircraft.talks = [first, !first];
            aircraft.go(35);
            aircraft.talks = [false; 2];
            aircraft.go(1);
        }
        assert_eq!(aircraft.told(), []);
    }
}

/// [2: ANN-083 limit] [2: ANN-084 limit]
#[test]
fn the_selected_course_may_differ_by_ten_degrees() {
    for (nav, which) in [(1, Which::First), (2, Which::Second)] {
        for (selected, inbound, is_off) in [
            (360, 10.0, false),
            (360, 10.5, true),
            (360, 350.0, false),
            (360, 349.5, true),
            (180, 190.0, false),
            (180, 1.0, true),
        ] {
            let mut aircraft = Aircraft::new();
            aircraft.signals[usize::from(nav == 2)] = localizer("IABC", inbound);
            let degrees = selected;
            aircraft.step(&[Act::SelectCourse { nav, degrees }]);
            aircraft.go(4);
            let expected = if is_off {
                Vec::from([About::CheckCourse(which)])
            } else {
                Vec::new()
            };
            assert_eq!(aircraft.told(), expected, "{nav}: {selected} {inbound}");
        }
    }
}

/// [2: ANN-342 limit]
#[test]
fn there_are_places_without_a_heading() {
    for (latitude, longitude, is_there) in [
        (72.0, 0.0, false),
        (72.1, 0.0, true),
        (65.0, -100.0, false),
        (65.1, -100.0, true),
        (65.1, -74.0, false),
        (65.1, -121.0, false),
        (70.0, -72.0, false),
        (70.1, -72.0, true),
        (70.1, -127.0, true),
        (70.1, -129.0, false),
        (70.1, -69.0, false),
        (70.0, 100.0, false),
        (70.1, 100.0, true),
        (70.1, 84.0, false),
        (70.1, 115.0, false),
        (-70.0, 0.0, false),
        (-70.1, 0.0, true),
        (-55.0, 140.0, false),
        (-55.1, 140.0, true),
        (-55.1, 119.0, false),
        (-55.1, 166.0, false),
    ] {
        let mut aircraft = Aircraft::new();
        aircraft.position = Some(at(latitude, longitude));
        aircraft.go(4);
        let expected = if is_there {
            Vec::from([About::TooFarNorthOrSouth])
        } else {
            Vec::new()
        };
        assert_eq!(aircraft.told(), expected, "{latitude} {longitude}");
    }
}
