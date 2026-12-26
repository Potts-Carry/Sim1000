// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::{Knots, Reading};
use sim1000_avionics::flight_display::FlightDisplay;

use super::*;
use crate::seen::{areas, instrument, is};

/// The upper and the lower end of the line.
fn line(airspeed: Reading<Knots>, trend: Option<f64>) -> Option<[f32; 2]> {
    let display = FlightDisplay {
        airspeed,
        airspeed_trend: trend.map(Knots),
        ..FlightDisplay::default()
    };
    let all = areas(&instrument(&display, 2), MAGENTA);
    let [corners] = &all[..] else {
        assert!(all.is_empty());
        return None;
    };
    // It stands beside the tape and before the yellow mark of the attitude, which begins at 248.
    assert!(corners.iter().all(|[x, _]| (240.5..248.0).contains(x)));
    let heights = || corners.iter().map(|[_, y]| *y);
    Some([
        heights().fold(f32::MAX, f32::min),
        heights().fold(f32::MIN, f32::max),
    ])
}

/// [2: PFD-018 normal] [2: PFD-018 limit] [2: PFD-250]
#[test]
fn the_line_goes_from_the_pointer_to_the_speed_of_six_seconds_later() {
    let middle = FIELD.centre().y;
    let knot = FIELD.h / 60.0;
    for (speed, trend, [top, low]) in [
        (100.0, 12.0, [middle - 12.0 * knot, middle]),
        (100.0, -9.0, [middle, middle + 9.0 * knot]),
        (100.0, 80.0, [FIELD.y, middle]),
        (100.0, -80.0, [middle, FIELD.bottom()]),
        // The scale begins at 20 kt.
        (25.0, -9.0, [middle, middle + 5.0 * knot]),
    ] {
        let there = line(is(speed), Some(trend)).unwrap();
        let far = (there[0] - top).abs().max((there[1] - low).abs());
        assert!(far < 0.1, "{speed} {trend}: {there:?}");
    }
}

/// [2: PFD-020 normal] [2: PFD-020 failure] [2: PFD-250]
#[test]
fn there_is_none_without_a_trend_and_below_the_scale() {
    assert_eq!(line(is(100.0), None), None);
    assert_eq!(line(Reading::no_data(), Some(9.0)), None);
    assert_eq!(line(is(19.9), Some(9.0)), None);
    assert!(line(is(20.0), Some(9.0)).is_some());
}
