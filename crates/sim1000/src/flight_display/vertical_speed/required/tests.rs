// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::{FeetPerMinute, Reading};
use sim1000_avionics::altitude_entry::CrossingAltitude;
use sim1000_avionics::flight_display::{FlightDisplay, HeightUnit};
use sim1000_avionics::navigation_status::NavigationStatus;
use sim1000_avionics::vertical_navigation::{Line, VerticalPath};

use crate::colours::{MAGENTA, POINTER};
use crate::seen::{Seen, areas, instrument, is};

fn told(unit: HeightUnit, required_fpm: Option<f64>, is_unusual: bool) -> Vec<Seen> {
    let vertical_speed: Reading<FeetPerMinute> = is(-500.0);
    let display = FlightDisplay {
        vertical_speed,
        height_unit: unit,
        is_unusual,
        navigation: NavigationStatus {
            way_down: Some(VerticalPath {
                target: CrossingAltitude::Feet(3_000.0),
                line: Some(Line {
                    above: 0.0,
                    required_fpm,
                }),
            }),
            ..NavigationStatus::default()
        },
        ..FlightDisplay::default()
    };
    instrument(&display, 4)
}

/// How far below zero the middle between its arms is.
fn below(seen: &[Seen]) -> Option<f32> {
    let all = areas(seen, MAGENTA);
    let [upper, lower] = &all[..] else {
        assert!(all.is_empty());
        return None;
    };
    Some((upper[0][1] + lower[0][1]) / 2.0 - 285.0)
}

/// [2: PFD-058 limit] [2: PFD-225]
#[test]
fn the_mark_stands_at_the_required_vertical_speed() {
    for (fpm, wanted) in [(-1_000.0, 67.3), (-500.0, 33.65), (-9_000.0, 134.6)] {
        for unit in [HeightUnit::Feet, HeightUnit::Meters] {
            let at = below(&told(unit, Some(fpm), false)).unwrap();
            assert!((at - wanted).abs() < 1.5, "{fpm}: {at}");
        }
    }
    assert_eq!(below(&told(HeightUnit::Feet, None, false)), None);
    assert_eq!(below(&told(HeightUnit::Feet, Some(-500.0), true)), None);
}

/// [2: PFD-058]
#[test]
fn it_lies_over_the_pointer() {
    let seen = told(HeightUnit::Feet, Some(-500.0), false);
    let first = |colour| seen.iter().position(|one| one.colour == colour);
    assert!(first(POINTER).unwrap() < first(MAGENTA).unwrap());
}
