// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_afcs::modes::Vertical;
use avionics_afcs::shown::Reference;
use avionics_base::readings::{FeetPerMinute, Reading};
use sim1000_avionics::autopilot::{Active, Autopilot, Look, Modes};
use sim1000_avionics::flight_display::{FlightDisplay, HeightUnit};

use super::*;
use crate::seen::{Seen, areas, instrument, is, words};

fn told(rate: Reading<FeetPerMinute>, kept: f64, unit: HeightUnit) -> Vec<Seen> {
    let (mode, look) = (Vertical::VerticalSpeed, Look::Steady);
    let display = FlightDisplay {
        vertical_speed: rate,
        height_unit: unit,
        autopilot: Autopilot {
            modes: Modes {
                vertical: Some(Active { mode, look }),
                reference: Some(Reference::VerticalSpeed(kept)),
                ..Modes::default()
            },
            ..Autopilot::default()
        },
        ..FlightDisplay::default()
    };
    instrument(&display, 4)
}

fn figures(seen: &[Seen]) -> Vec<String> {
    let all = words(seen, CYAN).into_iter();
    all.map(|(word, _)| word).collect()
}

/// How far the bug is above the middle of the scale.
fn bug(seen: &[Seen]) -> Option<f32> {
    areas(seen, CYAN).first().map(|half| 285.0 - half[0][1])
}

/// 2000 feet a minute are 134.6 units on the scale, which begins below the box: 02177-03b#fig-7-8.
///
/// [2: AFC-109]
#[test]
fn the_vertical_speed_that_is_kept_stands_over_the_scale_and_has_a_bug_on_it() {
    for (kept, word) in [(500.0, "500"), (-1_100.0, "-1100"), (0.0, "0")] {
        let seen = told(is(200.0), kept, HeightUnit::Feet);
        assert_eq!(figures(&seen), [word]);
        let there = bug(&seen).unwrap();
        assert!(
            (there - kept as f32 * 134.6 / 2_000.0).abs() < 0.1,
            "{there}"
        );
    }
}

/// [2: AFC-109]
#[test]
fn in_meters_the_box_has_the_unit_of_the_pointer() {
    let seen = told(is(0.0), 500.0, HeightUnit::Meters);
    // 500 feet a minute are 2.54 meters a second.
    assert_eq!(figures(&seen), ["2.5"]);
    assert!((bug(&seen).unwrap() - 500.0 * 134.6 / 2_000.0).abs() < 0.7);
}

/// [2: AFC-109 limit]
#[test]
fn a_vertical_speed_of_nothing_has_no_sign() {
    for nothing in [-0.0, -20.0, 20.0] {
        let feet = told(is(200.0), nothing, HeightUnit::Feet);
        assert_eq!(figures(&feet), ["0"]);
    }
    for nothing in [-0.0, -5.0] {
        let meters = told(is(200.0), nothing, HeightUnit::Meters);
        assert_eq!(figures(&meters), ["0.0"]);
    }
}

/// What is kept is known without the instrument, but its place on a scale that is not there is not.
///
/// [2: AFC-109]
#[test]
fn without_a_vertical_speed_the_box_stays_and_the_bug_goes() {
    let seen = told(Reading::default(), -700.0, HeightUnit::Feet);
    assert_eq!(figures(&seen), ["-700"]);
    assert_eq!(bug(&seen), None);
}

/// [2: AFC-109]
#[test]
fn nothing_is_there_while_no_vertical_speed_is_kept() {
    let display = FlightDisplay {
        vertical_speed: is(300.0),
        ..FlightDisplay::default()
    };
    let seen = instrument(&display, 4);
    assert!(figures(&seen).is_empty() && bug(&seen).is_none());
}
