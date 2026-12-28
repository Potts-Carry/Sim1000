// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::Failure;
use sim1000_avionics::flight_display::FlightDisplay;

use super::*;
use crate::colours;
use crate::seen::{Seen, Shape, areas, crossed, instrument, is, lines, words};

fn told(vertical_speed: Reading<FeetPerMinute>, unit: HeightUnit) -> Vec<Seen> {
    let display = FlightDisplay {
        vertical_speed,
        height_unit: unit,
        ..FlightDisplay::default()
    };
    instrument(&display, 4)
}

/// Meters a second as feet a minute.
fn meters(rate: f64) -> f64 {
    rate * 60.0 / 0.3048
}

/// How far the tip of the pointer is above zero.
fn tip(seen: &[Seen]) -> f32 {
    let pointers = areas(seen, colours::POINTER);
    assert_eq!(pointers.len(), 1);
    285.0 - pointers[0][0][1]
}

/// The figures in the pointer, and those of the scale from the highest.
fn figures(seen: &[Seen]) -> (Option<String>, Vec<String>) {
    let mut words = words(seen, WHITE);
    words.sort_by(|(_, a), (_, b)| a[1].total_cmp(&b[1]));
    let (inside, scale): (Vec<_>, Vec<_>) = words.into_iter().partition(|(_, [x, _])| *x > 850.0);
    let inside = inside.into_iter().next();
    let scale = scale.into_iter().map(|(word, _)| word);
    (inside.map(|(word, _)| word), scale.collect())
}

#[test]
fn the_scale_stands_still_with_a_figure_each_thousand_and_a_short_tick_between() {
    let ticks = |seen: &[Seen], long: f32| {
        let all = lines(seen, WHITE, 1.6).into_iter();
        let these = all.filter(|[a, b]| (b[0] - a[0] - long).abs() < 0.1);
        let mut out: Vec<f32> = these
            .map(|[a, _]| ((285.0 - a[1]) * 2_000.0 / 134.6).round())
            .collect();
        out.sort_by(f32::total_cmp);
        out
    };
    for rate in [0.0, -700.0, 5_000.0] {
        let seen = told(is(rate), HeightUnit::Feet);
        assert_eq!(ticks(&seen, 14.5), [-2_000.0, -1_000.0, 1_000.0, 2_000.0]);
        assert_eq!(ticks(&seen, 9.5), [-1_500.0, -500.0, 500.0, 1_500.0]);
        assert_eq!(figures(&seen).1, ["2", "1", "1", "2"]);
        let seen = told(is(rate), HeightUnit::Meters);
        // 5 and 10 meters a second stand where 1000 and 2000 feet a minute do.
        assert_eq!(ticks(&seen, 14.5), [-2_000.0, -1_000.0, 1_000.0, 2_000.0]);
        assert_eq!(figures(&seen).1, ["10", "5", "5", "10"]);
    }
}

#[test]
fn the_pointer_stands_at_its_rate() {
    for rate in [-1_500.0, -600.0, 0.0, 80.0, 1_000.0] {
        let up = tip(&told(is(rate), HeightUnit::Feet));
        assert!((up - rate as f32 * 0.0673).abs() < 0.1, "{rate}: {up}");
    }
}

#[test]
fn the_rate_stands_in_the_pointer_from_more_than_a_hundred_feet_a_minute() {
    let shown = |rate: f64| figures(&told(is(rate), HeightUnit::Feet)).0;
    for quiet in [0.0, 100.0, -100.0] {
        assert_eq!(shown(quiet), None, "{quiet}");
    }
    assert_eq!(shown(100.5).as_deref(), Some("100"));
    assert_eq!(shown(-100.5).as_deref(), Some("-100"));
    assert_eq!(shown(-610.0).as_deref(), Some("-600"));
    let shown = |rate: f64| figures(&told(is(meters(rate)), HeightUnit::Meters)).0;
    assert_eq!(shown(0.49), None);
    assert_eq!(shown(-0.61).as_deref(), Some("-0.6"));
    assert_eq!(shown(5.0).as_deref(), Some("5.0"));
}

/// [2: PFD-235]
#[test]
fn the_rate_goes_in_steps_of_fifty_feet_or_a_tenth_of_a_meter() {
    let shown = |rate: Reading<FeetPerMinute>, unit| figures(&told(rate, unit)).0.unwrap();
    for (rate, figure) in [
        (124.0, "100"),
        (126.0, "150"),
        (174.0, "150"),
        (1_026.0, "1050"),
        (-124.0, "-100"),
        (-126.0, "-150"),
        (-1_974.0, "-1950"),
    ] {
        assert_eq!(shown(is(rate), HeightUnit::Feet), figure, "{rate}");
    }
    for (rate, figure) in [
        (1.24, "1.2"),
        (1.26, "1.3"),
        (-1.24, "-1.2"),
        (-1.26, "-1.3"),
    ] {
        let seen = shown(is(meters(rate)), HeightUnit::Meters);
        assert_eq!(seen, figure, "{rate}");
    }
}

#[test]
fn a_rate_of_four_figures_does_not_run_into_the_tip() {
    let size = |rate: f64| {
        let seen = told(is(rate), HeightUnit::Feet);
        let mut texts = seen.into_iter().filter_map(|one| match one.shape {
            Shape::Text(_, [x, _], size, _) if x > 850.0 => Some(size),
            _ => None,
        });
        texts.next().unwrap()
    };
    assert!((size(-600.0) - 14.7).abs() < 0.01);
    assert!(size(-9_950.0) < 14.7);
}

#[test]
fn beyond_the_scale_the_pointer_stays_at_its_end_and_the_rate_goes_on() {
    for (rate, side, figure) in [(3_400.0, 1.0, "3400"), (-2_600.0, -1.0, "-2600")] {
        let seen = told(is(rate), HeightUnit::Feet);
        assert!((tip(&seen) - side * 134.6).abs() < 0.1);
        assert_eq!(figures(&seen).0.as_deref(), Some(figure));
    }
    let seen = told(is(meters(12.5)), HeightUnit::Meters);
    assert!((tip(&seen) - 134.6).abs() < 0.1);
    assert_eq!(figures(&seen).0.as_deref(), Some("12.5"));
}

/// [2: SYS-088 failure]
#[test]
fn without_a_vertical_speed_a_red_cross_lies_over_the_scale() {
    for (unit, right) in [(HeightUnit::Feet, 855.0), (HeightUnit::Meters, 862.0)] {
        for lost in [Reading::failed(Failure::Told), Reading::no_data()] {
            let seen = told(lost, unit);
            assert!(crossed(&seen, [808.5, 132.5], [right, 437.5]));
            assert!(areas(&seen, colours::POINTER).is_empty());
            // Eight ticks stay and the notch, which is wider.
            let dim = Rgba8::rgb(191, 127, 127);
            assert_eq!(lines(&seen, dim, 1.6).len(), 8);
            assert_eq!(lines(&seen, dim, 1.8).len(), 1);
        }
    }
}

/// [2: SYS-088, PFD-236 invalid]
#[test]
fn a_rate_for_which_the_pointer_has_no_room_is_crossed_out() {
    let gone = |rate: f64| {
        crossed(
            &told(is(rate), HeightUnit::Feet),
            [808.5, 132.5],
            [855.0, 437.5],
        )
    };
    assert!(!gone(-9_950.0));
    for rate in [9_951.0, -12_000.0, 1e300] {
        assert!(gone(rate), "{rate}");
    }
}
