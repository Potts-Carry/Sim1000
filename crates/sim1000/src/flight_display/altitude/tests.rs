// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::Failure;
use sim_glass::Rgba8;
use sim1000_avionics::flight_display::FlightDisplay;

use super::*;
use crate::seen::{Seen, crossed, instrument, is, lines, words};

fn told(altitude: Reading<Feet>, altimeter: AltimeterSetting, unit: HeightUnit) -> Vec<Seen> {
    let display = FlightDisplay {
        altitude,
        altimeter,
        height_unit: unit,
        ..FlightDisplay::default()
    };
    instrument(&display, 3)
}

fn at(altitude: f64, unit: HeightUnit) -> Vec<Seen> {
    told(is(altitude), AltimeterSetting::Standard, unit)
}

/// The ticks that are this long, from the lowest, when `view` of the unit fill the 340 units of the tape
/// and `now` stands at the pointer.
fn ticks(seen: &[Seen], long: f32, now: f32, view: f32) -> Vec<f32> {
    let all = lines(seen, WHITE, 2.0).into_iter();
    let these = all.filter(|[a, b]| ((a[0] - b[0]).abs() - long).abs() < 0.1);
    let value = these.map(|[a, _]| (now + (285.0 - a[1]) * view / 340.0).round());
    let mut out: Vec<f32> = value.collect();
    out.sort_by(f32::total_cmp);
    out
}

/// The figures of the tape, the hundreds before the rest.
fn labels(seen: &[Seen]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (word, [_, y]) in words(seen, FIGURES) {
        // What stands lower than its tick is the smaller part.
        let small = (y - 285.0 + 1.5).rem_euclid(340.0 / 6.0);
        match out.last_mut() {
            Some(before) if small > 1.0 && small < 2.0 => before.push_str(&word),
            _ => out.push(word),
        }
    }
    out
}

/// The figures in the pointer that stand at rest, from the left.
fn counted(altitude: f64, unit: HeightUnit) -> String {
    let words = words(&at(altitude, unit), WHITE).into_iter();
    let mut here: Vec<_> = words
        .filter(|(_, [_, y])| (y - 285.0).abs() < 0.1)
        .collect();
    here.sort_by(|(_, a), (_, b)| a[0].total_cmp(&b[0]));
    here.into_iter().map(|(word, _)| word).collect()
}

/// [2: PFD-032 normal]
#[test]
fn six_hundred_feet_are_in_view_with_a_figure_each_hundred_and_a_tick_each_twenty() {
    let seen = at(10_000.0, HeightUnit::Feet);
    let long = ticks(&seen, 15.0, 10_000.0, 600.0);
    let hundreds = [-3, -2, -1, 0, 1, 2, 3].map(|hundred| 10_000.0 + 100.0 * hundred as f32);
    assert_eq!(long, hundreds);
    let short = ticks(&seen, 8.0, 10_000.0, 600.0);
    // Four between each two long ones.
    assert_eq!(short.len(), 24);
    assert!(
        short
            .iter()
            .all(|value| value % 20.0 == 0.0 && value % 100.0 != 0.0)
    );
    assert_eq!(
        labels(&seen),
        ["9700", "9800", "9900", "10000", "10100", "10200", "10300"]
    );
}

#[test]
fn in_meters_a_hundred_and_eighty_are_in_view() {
    // 1620 m, as in 02177-03b#fig-2-8.
    let seen = at(1_620.0 / 0.3048, HeightUnit::Meters);
    let long = ticks(&seen, 15.0, 1_620.0, 180.0);
    assert_eq!(long, [1_550.0, 1_600.0, 1_650.0, 1_700.0]);
    let short = ticks(&seen, 8.0, 1_620.0, 180.0);
    assert_eq!(short.first(), Some(&1_530.0));
    assert_eq!(short.last(), Some(&1_710.0));
    assert!(
        short
            .iter()
            .all(|value| value % 10.0 == 0.0 && value % 50.0 != 0.0)
    );
}

#[test]
fn the_name_of_the_unit_stands_near_the_foot() {
    for (unit, name) in [(HeightUnit::Feet, "FEET"), (HeightUnit::Meters, "METERS")] {
        let words = words(&at(1_000.0, unit), CYAN);
        let (_, [_, y]) = words.iter().find(|(word, _)| word == name).unwrap();
        assert!((430.0..455.0).contains(y));
    }
}

/// [2: PFD-032 normal]
#[test]
fn the_counter_shows_the_altitude_in_steps_of_its_lowest_wheel() {
    assert_eq!(counted(10_000.0, HeightUnit::Feet), "10000");
    assert_eq!(counted(1_120.0, HeightUnit::Feet), "1120");
    assert_eq!(counted(40.0, HeightUnit::Feet), "40");
    assert_eq!(counted(0.0, HeightUnit::Feet), "00");
    assert_eq!(counted(-240.0, HeightUnit::Feet), "-240");
    assert_eq!(counted(-0.0, HeightUnit::Meters), "00");
}

/// [2: PFD-236 limit]
#[test]
fn an_altitude_that_the_counter_cannot_hold_is_crossed_out() {
    let gone = |altitude: f64| {
        crossed(
            &at(altitude, HeightUnit::Feet),
            [703.5, 115.0],
            [808.5, 455.0],
        )
    };
    assert!(!gone(99_980.0));
    assert!(!gone(-9_900.0));
    for altitude in [99_981.0, 1e300, -10_000.0, -99_000.0] {
        assert!(gone(altitude), "{altitude}");
    }
}

/// [2: SYS-090 failure]
#[test]
fn without_an_altitude_a_red_cross_lies_over_the_tape_and_the_setting_stays() {
    let set = AltimeterSetting::InchesOfMercury { hundredths: 2_996 };
    for lost in [Reading::failed(Failure::Told), Reading::no_data()] {
        let seen = told(lost, set, HeightUnit::Feet);
        assert!(crossed(&seen, [703.5, 115.0], [808.5, 455.0]));
        assert_eq!(set_to(set, lost), ["29.96", "IN"]);
        // The ticks stay.
        assert_eq!(lines(&seen, Rgba8::rgb(191, 127, 127), 2.0).len(), 31);
    }
}

/// What stands in the box of the setting.
fn set_to(setting: AltimeterSetting, altitude: Reading<Feet>) -> Vec<String> {
    let words = words(&told(altitude, setting, HeightUnit::Feet), CYAN).into_iter();
    let below = words.filter(|(_, [_, y])| *y > 455.0);
    below.map(|(word, _)| word).collect()
}

/// [2: PFD-043 normal]
#[test]
fn the_setting_stands_below_in_the_unit_in_which_it_was_chosen() {
    let set = |setting| set_to(setting, is(5_000.0));
    let inches = |hundredths| AltimeterSetting::InchesOfMercury { hundredths };
    assert_eq!(set(inches(2_992)), ["29.92", "IN"]);
    assert_eq!(set(inches(3_005)), ["30.05", "IN"]);
    assert_eq!(
        set(AltimeterSetting::Hectopascals { whole: 987 }),
        ["987", "HPA"]
    );
}

/// [2: PFD-044 normal]
#[test]
fn the_standard_setting_is_named_and_has_no_figure() {
    assert_eq!(
        set_to(AltimeterSetting::Standard, is(18_000.0)),
        ["STD BARO"]
    );
}

/// [2: PFD-271]
#[test]
fn a_setting_that_flashes_leaves_its_box_empty_for_a_while() {
    let mut display = FlightDisplay {
        altimeter: AltimeterSetting::InchesOfMercury { hundredths: 3_005 },
        ..FlightDisplay::default()
    };
    let seen = |display: &FlightDisplay| {
        let seen = instrument(display, 3);
        let box_there = crate::seen::areas(&seen, BOX).len();
        let words = words(&seen, CYAN).into_iter().map(|(word, _)| word);
        (box_there, words.collect::<Vec<_>>().join(" "))
    };
    let (boxes, said) = seen(&display);
    assert!(said.contains("30.05"), "{said}");
    display.settings.is_altimeter_dark = true;
    assert_eq!(
        seen(&display),
        (boxes, said.replace("30.05 IN", "").trim().to_owned())
    );
}

/// [2: PFD-032 limit]
#[test]
fn the_sign_comes_when_the_nearest_figure_is_no_longer_the_zero() {
    let signs = |altitude: f64| {
        let words = words(&at(altitude, HeightUnit::Feet), WHITE).into_iter();
        words.filter(|(word, _)| word == "-").count()
    };
    for (altitude, count) in [(10.0, 0), (-10.0, 0), (-10.1, 1), (-20.0, 1), (-39.0, 1)] {
        assert_eq!(signs(altitude), count, "{altitude}");
    }
}

#[test]
fn the_figures_of_the_tape_have_a_sign_below_zero_and_not_at_it() {
    let all = words(&at(0.0, HeightUnit::Feet), FIGURES).into_iter();
    let signs = all.filter(|(word, _)| word.starts_with('-'));
    let mut below: Vec<String> = signs.map(|(word, _)| word).collect();
    below.sort();
    assert_eq!(below, ["-1", "-2", "-3"]);
}
