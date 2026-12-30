// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim1000_avionics::altitude_entry::CrossingAltitude::{Feet, Level};
use sim1000_avionics::navigation_status::NavigationStatus;
use sim1000_avionics::vertical_navigation::VerticalPath;

use super::*;
use crate::seen::{seen, words};

fn told(unit: HeightUnit, target: CrossingAltitude, is_unusual: bool) -> Vec<(String, [f32; 2])> {
    let display = FlightDisplay {
        height_unit: unit,
        is_unusual,
        navigation: NavigationStatus {
            way_down: Some(VerticalPath { target, line: None }),
            ..NavigationStatus::default()
        },
        ..FlightDisplay::default()
    };
    let all = words(&seen(&display), MAGENTA).into_iter();
    all.filter(|(_, [x, y])| {
        (FIELD.x..FIELD.right()).contains(x) && (FIELD.y..FIELD.bottom()).contains(y)
    })
    .collect()
}

/// [2: PFD-078, PFD-084]
#[test]
fn the_altitude_stands_in_its_box_also_before_there_is_a_line() {
    for (unit, target, wanted) in [
        (HeightUnit::Feet, Feet(11_900.0), "11900"),
        (HeightUnit::Feet, Feet(800.0), "800"),
        (HeightUnit::Meters, Feet(5_000.0), "1524"),
        (HeightUnit::Feet, Level(180), "FL180"),
        (HeightUnit::Meters, Level(80), "FL080"),
    ] {
        let all = told(unit, target, false);
        let text: String = all.into_iter().map(|(text, _)| text).collect();
        assert_eq!(text, wanted);
    }
}

/// [2: PFD-225]
#[test]
fn at_an_unusual_attitude_it_goes() {
    assert!(told(HeightUnit::Feet, Feet(3_000.0), true).is_empty());
}
