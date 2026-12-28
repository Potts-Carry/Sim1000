// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::{Feet, Reading};
use sim1000_avionics::flight_display::{FlightDisplay, Settings};
use sim1000_avionics::minimum_altitude::Compensated;

use super::*;
use crate::seen::{Seen, areas, instrument, is, texts, words};

/// The altimeter at this altitude with a minimum altitude of 1180 feet.
fn told(altitude: Reading<Feet>, stage: Stage, is_unusual: bool) -> Vec<Seen> {
    let minimum = MinimumAltitude {
        feet: 1_180,
        stage,
        ..MinimumAltitude::default()
    };
    drawn(altitude, minimum, is_unusual)
}

/// The altimeter at this altitude with this minimum altitude.
fn drawn(altitude: Reading<Feet>, minimum: MinimumAltitude, is_unusual: bool) -> Vec<Seen> {
    let display = FlightDisplay {
        altitude,
        is_unusual,
        settings: Settings {
            minimum: Some(minimum),
            ..Settings::default()
        },
        ..FlightDisplay::default()
    };
    instrument(&display, 3)
}

fn figures(seen: &[Seen], colour: Rgba8) -> Vec<String> {
    let all = words(seen, colour).into_iter();
    let here = all.filter(|(_, [x, y])| *x < 700.0 && *y > 455.0);
    here.map(|(word, _)| word).collect()
}

/// The heights of the ends of the bar and of its notch, where a bug is drawn in this colour.
/// Above the tape stands the mark of the selected altitude, which has the same colour.
fn notches(seen: &[Seen], colour: Rgba8) -> Vec<[f32; 2]> {
    let all = areas(seen, colour).into_iter().flatten();
    let mut all: Vec<_> = all
        .filter(|[x, y]| (711.0..724.0).contains(x) && *y > 110.0)
        .collect();
    all.sort_by(|a, b| a[1].total_cmp(&b[1]));
    all
}

/// [2: PFD-188] [2: PFD-189, PFD-190, PFD-191]
#[test]
fn box_and_bug_have_the_colour_of_the_stage() {
    for (stage, colour) in [
        (Stage::Set, CYAN),
        (Stage::Near, WHITE),
        (Stage::Reached, AMBER),
    ] {
        // Sixty feet are 34 units.
        let seen = told(is(1_240.0), stage, false);
        let all = figures(&seen, colour);
        assert!(all.contains(&"1180".to_owned()) && all.contains(&"FT".to_owned()));
        let names = texts(&seen, WHITE);
        for name in [("BARO", [593.5, 461.5]), ("MIN", [594.5, 473.8])] {
            assert!(names.contains(&(name.0.to_owned(), name.1)), "{names:?}");
        }
        let bug = notches(&seen, colour);
        let (top, foot) = (bug.first().unwrap(), bug.last().unwrap());
        assert!(
            (top[1] - 297.5).abs() < 0.1 && (foot[1] - 340.5).abs() < 0.1,
            "{bug:?}"
        );
        let tip = bug.iter().find(|[x, _]| *x == 711.5).unwrap();
        assert!((tip[1] - 319.0).abs() < 0.1);
    }
}

/// [2: PFD-188]
#[test]
fn the_bug_is_on_the_tape_only_in_its_range_and_the_box_stays() {
    for altitude in [is(5_000.0), Reading::no_data()] {
        let seen = told(altitude, Stage::Set, false);
        assert!(figures(&seen, CYAN).contains(&"1180".to_owned()));
        let in_view = |[_, y]: &[f32; 2]| (100.0..470.0).contains(y);
        assert!(!notches(&seen, CYAN).iter().any(in_view));
    }
}

/// [2: PFD-221]
#[test]
fn both_go_at_an_unusual_attitude() {
    let seen = told(is(1_240.0), Stage::Set, true);
    assert!(figures(&seen, CYAN).is_empty() && notches(&seen, CYAN).is_empty());
}

/// One of 1180 feet of which the temperature makes this, near 1240 feet.
fn corrected(feet: Option<u16>, stage: Stage) -> Vec<Seen> {
    let minimum = MinimumAltitude {
        feet: 1_180,
        compensated: Some(Compensated { air: None, feet }),
        stage,
    };
    drawn(is(1_240.0), minimum, false)
}

/// [2: PFD-188] [2: PFD-189, PFD-190, PFD-191]
#[test]
fn one_that_the_temperature_corrects_has_its_own_name_and_colour() {
    for (stage, colour) in [
        (Stage::Set, MAGENTA),
        (Stage::Near, WHITE),
        (Stage::Reached, AMBER),
    ] {
        let seen = corrected(Some(1_275), stage);
        let all = figures(&seen, colour);
        assert!(all.contains(&"1275".to_owned()), "{all:?}");
        let names = figures(&seen, WHITE);
        assert!(names.contains(&"COMP".to_owned()) && names.contains(&"MIN".to_owned()));
        assert!(!names.contains(&"BARO".to_owned()));
        // The bug stands at the corrected altitude: 35 feet above the aircraft are 20 units.
        let bug = notches(&seen, colour);
        let tip = bug.iter().find(|[x, _]| *x == 711.5).unwrap();
        assert!((tip[1] - 265.2).abs() < 0.2, "{tip:?}");
    }
}

/// [2: PFD-265 invalid]
#[test]
fn without_a_corrected_altitude_the_box_has_lines_and_the_tape_no_bug() {
    let seen = corrected(None, Stage::Set);
    assert_eq!(figures(&seen, MAGENTA), ["FT"]);
    let all = areas(&seen, MAGENTA).into_iter();
    let lines = all.filter(|corners| corners[0][1] == FIGURES[1] + 5.5);
    assert_eq!(lines.count(), 4);
    assert!(notches(&seen, MAGENTA).is_empty());
}
