// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::Reading;
use sim_glass::Rgba8;
use sim1000_avionics::flight_display::{FlightDisplay, HeightUnit};

use super::*;
use crate::seen::{Seen, areas, instrument, is, near, words};

fn told(selected: SelectedAltitude) -> FlightDisplay {
    FlightDisplay {
        altitude: is(4_000.0),
        selected_altitude: selected,
        ..FlightDisplay::default()
    }
}

fn at(feet: i32) -> SelectedAltitude {
    SelectedAltitude {
        feet: Some(feet),
        ..SelectedAltitude::default()
    }
}

/// What stands above the tape in this colour.
fn figures(seen: &[Seen], colour: Rgba8) -> String {
    let words = words(seen, colour).into_iter();
    let above = words.filter(|(_, [_, y])| *y < FIELD.y);
    above.map(|(word, _)| word).collect()
}

/// The middle of the bug on the tape.
fn bug_at(seen: &[Seen]) -> Option<f32> {
    let all = areas(seen, CYAN);
    let is_tip = |[x, _]: &&[f32; 2]| (*x - ON_TAPE.tip).abs() < 0.1;
    let mut tips = all.iter().flatten().filter(is_tip);
    tips.next().map(|[_, y]| *y)
}

/// [2: PFD-035 normal] [2: PFD-035 limit]
#[test]
fn the_bug_stands_at_the_altitude_and_is_held_at_the_edge() {
    let every = f64::from(FIELD.h) / 600.0;
    let middle = f64::from(FIELD.centre().y);
    for (feet, y) in [
        (4_000, middle),
        (4_200, middle - 200.0 * every),
        (3_800, middle + 200.0 * every),
        (4_300, f64::from(FIELD.y)),
        (9_000, f64::from(FIELD.y)),
        (-1_000, f64::from(FIELD.bottom())),
    ] {
        let there = bug_at(&instrument(&told(at(feet)), 3)).unwrap();
        assert!((f64::from(there) - y).abs() < 0.1, "{feet}: {there}");
    }
}

/// [2: PFD-035 failure]
#[test]
fn without_an_altitude_the_box_stays_and_the_bug_goes() {
    let display = FlightDisplay {
        altitude: Reading::no_data(),
        ..told(at(4_000))
    };
    let seen = instrument(&display, 3);
    assert_eq!(bug_at(&seen), None);
    assert_eq!(figures(&seen, CYAN), "4000");
}

/// [2: PFD-036]
#[test]
fn lines_stand_in_the_box_while_nothing_is_selected() {
    let seen = instrument(&told(SelectedAltitude::default()), 3);
    assert_eq!(figures(&seen, CYAN), "");
    assert_eq!(bug_at(&seen), None);
    let lines = LINES.map(|from| [LINE.x + from, LINE.y]);
    let there = areas(&seen, CYAN);
    for corner in lines {
        assert!(there.iter().flatten().any(|at| near(*at, corner)));
    }
}

/// [2: PFD-174, PFD-175, PFD-176]
#[test]
fn the_box_tells_by_its_colours_what_the_alerter_says() {
    for (stage, colour, others) in [
        (Stage::Far, CYAN, [BLACK, AMBER]),
        (Stage::Approaching, BLACK, [CYAN, AMBER]),
        (Stage::Reached, CYAN, [BLACK, AMBER]),
        (Stage::Left, AMBER, [BLACK, CYAN]),
    ] {
        let seen = instrument(
            &told(SelectedAltitude {
                stage,
                ..at(12_300)
            }),
            3,
        );
        assert_eq!(figures(&seen, colour), "12300", "{stage:?}");
        for other in others {
            assert_eq!(figures(&seen, other), "", "{stage:?}");
        }
        let corner = [PLACE.x, PLACE.y];
        let grounds = areas(&seen, CYAN);
        let is_cyan = grounds.iter().flatten().any(|at| near(*at, corner));
        assert_eq!(is_cyan, stage == Stage::Approaching, "{stage:?}");
        // The figures are gone in one half of the flashing.
        let dark = SelectedAltitude {
            stage,
            is_dark: true,
            ..at(12_300)
        };
        assert_eq!(figures(&instrument(&told(dark), 3), colour), "");
    }
}

/// [2: PFD-035]
#[test]
fn on_a_scale_in_meters_the_altitude_is_in_meters_too() {
    let display = FlightDisplay {
        height_unit: HeightUnit::Meters,
        ..told(at(4_200))
    };
    let seen = instrument(&display, 3);
    assert_eq!(figures(&seen, CYAN), "1280");
    let every = FIELD.h / 180.0;
    let y = FIELD.centre().y - 200.0 * 0.3048 * every;
    let there = bug_at(&seen).unwrap();
    assert!((there - y).abs() < 0.1, "{there}");
}
