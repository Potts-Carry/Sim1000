// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::Failure;
use sim1000_avionics::flight_display::{FlightDisplay, HeightUnit};

use super::*;
use crate::seen::{areas, instrument, is};

/// The upper and the lower end of the line.
fn line(vertical_speed: Reading<FeetPerMinute>, height_unit: HeightUnit) -> Option<[f32; 2]> {
    let display = FlightDisplay {
        altitude: is(4_000.0),
        vertical_speed,
        height_unit,
        ..FlightDisplay::default()
    };
    let all = areas(&instrument(&display, 3), MAGENTA);
    let [corners] = &all[..] else {
        assert!(all.is_empty());
        return None;
    };
    assert!(corners.iter().all(|[x, _]| (FIELD.x..710.0).contains(x)));
    let heights = || corners.iter().map(|[_, y]| *y);
    Some([
        heights().fold(f32::MAX, f32::min),
        heights().fold(f32::MIN, f32::max),
    ])
}

/// [2: PFD-037 normal] [2: PFD-037 limit]
#[test]
fn the_line_ends_at_the_altitude_of_six_seconds_later() {
    let middle = FIELD.centre().y;
    let foot = FIELD.h / 600.0;
    let meter = FIELD.h / 180.0;
    for (speed, unit, [top, low]) in [
        (500.0, HeightUnit::Feet, [middle - 50.0 * foot, middle]),
        (-1_200.0, HeightUnit::Feet, [middle, middle + 120.0 * foot]),
        (
            1_000.0,
            HeightUnit::Meters,
            [middle - 30.48 * meter, middle],
        ),
        (6_000.0, HeightUnit::Feet, [FIELD.y, middle]),
        (-6_000.0, HeightUnit::Feet, [middle, FIELD.bottom()]),
    ] {
        let there = line(is(speed), unit).unwrap();
        let far = (there[0] - top).abs().max((there[1] - low).abs());
        assert!(far < 0.1, "{speed}: {there:?}");
    }
}

/// [2: PFD-037 invalid] [2: PFD-242]
#[test]
fn there_is_none_at_a_constant_altitude_or_without_the_speed() {
    let line = |speed| line(speed, HeightUnit::Feet);
    for speed in [0.0, 49.0, -49.0] {
        assert_eq!(line(is(speed)), None, "{speed}");
    }
    assert!(line(is(50.0)).is_some() && line(is(-50.0)).is_some());
    assert_eq!(line(Reading::no_data()), None);
    assert_eq!(line(Reading::failed(Failure::Told)), None);
}

#[test]
fn it_goes_with_the_altitude() {
    let display = FlightDisplay {
        vertical_speed: is(500.0),
        ..FlightDisplay::default()
    };
    assert!(areas(&instrument(&display, 3), MAGENTA).is_empty());
}
