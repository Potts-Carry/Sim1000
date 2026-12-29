// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::{Celsius, Reading};
use sim1000_avionics::flight_display::Outside;
use sim1000_avionics::temperatures::Temperatures;

use super::*;
use crate::seen::{Seen, areas, crossed, instrument, is, lines, texts};

const SCENE: usize = 13;

fn told(
    outside: Reading<Celsius>,
    above_standard: Reading<Celsius>,
    is_unusual: bool,
) -> Vec<Seen> {
    let display = FlightDisplay {
        outside: Outside {
            temperatures: Temperatures {
                outside,
                above_standard,
            },
            ..Outside::default()
        },
        is_unusual,
        ..FlightDisplay::default()
    };
    instrument(&display, SCENE)
}

fn words(seen: &[Seen]) -> Vec<String> {
    let texts = texts(seen, WHITE).into_iter();
    texts.map(|(text, _)| text).collect()
}

fn is_crossed(seen: &[Seen], field: Rect) -> bool {
    let [left, top] = [field.x + ROOM.x, field.y + ROOM.y];
    crossed(seen, [left, top], [left + ROOM.w, top + ROOM.h])
}

/// [2: PFD-167 normal] [2: PFD-229 normal] [2: PFD-260]
#[test]
fn each_temperature_has_its_name_whole_degrees_and_its_unit() {
    let seen = told(is(5.4), is(0.3), false);
    assert_eq!(words(&seen), ["OAT", "C", "5°", "ISA", "C", "+0°"]);
    let all = texts(&seen, WHITE);
    assert!(all.contains(&("OAT".to_owned(), [2.0, 726.5])));
    assert!(all.contains(&("ISA".to_owned(), [102.0, 726.5])));
    // The unit stands on the line of the figures, and each field has its rule.
    assert!(all.contains(&("C".to_owned(), [89.3, 726.9])));
    assert!(all.contains(&("C".to_owned(), [189.3, 726.9])));
    let rules = areas(&seen, RULE);
    let begins: Vec<_> = rules.iter().map(|corners| corners[0]).collect();
    assert_eq!(begins, [[99.0, 687.5], [199.0, 687.5]]);
    let seen = told(is(-0.4), is(-0.4), false);
    assert_eq!(words(&seen), ["OAT", "C", "0°", "ISA", "C", "+0°"]);
    let seen = told(is(-21.6), is(-12.5), false);
    assert_eq!(words(&seen), ["OAT", "C", "-22°", "ISA", "C", "-13°"]);
}

/// A difference is only stretched: it has no other zero.
///
/// [2: PFD-167]
#[test]
fn both_are_written_in_degrees_fahrenheit_when_the_crew_wants_that() {
    let temperatures = Temperatures {
        outside: is(-10.2),
        above_standard: is(-5.0),
    };
    let mut display = FlightDisplay::default();
    display.outside.temperatures = temperatures;
    display.units.temperature = TemperatureUnit::Fahrenheit;
    let seen = instrument(&display, SCENE);
    assert_eq!(words(&seen), ["OAT", "F", "14°", "ISA", "F", "-9°"]);
}

/// [2: SYS-091 invalid] [2: PFD-260]
#[test]
fn a_temperature_that_is_missing_is_crossed_out_beside_its_name() {
    let seen = told(is(5.0), Reading::no_data(), false);
    assert_eq!(words(&seen), ["OAT", "C", "5°", "ISA"]);
    assert!(!is_crossed(&seen, OUTSIDE) && is_crossed(&seen, STANDARD));
    let seen = told(Reading::no_data(), Reading::no_data(), false);
    assert_eq!(words(&seen), ["OAT", "ISA"]);
    let crosses = lines(&seen, Rgba8::rgb(255, 0, 0), 1.5);
    let begins = |at: f32| {
        crosses
            .iter()
            .filter(|[[x, _], _]| (x - at).abs() < 0.01)
            .count()
    };
    assert_eq!(crosses.len(), 4, "{crosses:?}");
    let grounds = areas(&seen, LOST.tint);
    let begins_at: Vec<_> = grounds.iter().map(|corners| corners[0]).collect();
    assert_eq!(begins_at, [[38.7, 717.5], [138.7, 717.5]]);
    // Each has a line from either of its upper corners.
    assert_eq!([38.7, 89.3, 138.7, 189.3].map(begins), [1; 4]);
}

/// [2: PFD-214] [2: PFD-260]
#[test]
fn both_go_at_an_unusual_attitude() {
    for reading in [is(5.0), Reading::no_data()] {
        let seen = told(reading, reading, true);
        assert!(seen.is_empty(), "{seen:?}");
    }
}
