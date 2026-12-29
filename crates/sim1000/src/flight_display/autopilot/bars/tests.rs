// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim1000_avionics::autopilot::Autopilot;
use sim1000_avionics::flight_display::FlightDisplay;

use super::*;
use crate::colours::YELLOW;
use crate::seen::{At, Seen, areas, attitude, instrument, near};

fn told(roll_deg: f64, pitch_deg: f64, pitch: f64, bank: f64) -> Vec<Seen> {
    let display = FlightDisplay {
        autopilot: Autopilot {
            bars: Some(Commands {
                roll_deg,
                pitch_deg,
            }),
            ..Autopilot::default()
        },
        ..attitude(pitch, bank, 0.0)
    };
    instrument(&display, 1)
}

/// The point of the bars, and the lower outer corner of the left one and of the right one.
fn place(seen: &[Seen]) -> [At; 3] {
    let parts = areas(seen, MAGENTA);
    assert_eq!(parts.len(), 4);
    [parts[0][0], parts[1][1], parts[3][1]]
}

/// What does as it is asked to has the symbol right in the bars, whose edges end where its wedges begin:
/// 02177-03b#fig-7-4.
///
/// [2: AFC-083]
#[test]
fn an_aircraft_that_does_as_it_is_asked_to_lies_in_the_bars() {
    for (roll, pitch) in [(0.0, 0.0), (20.0, -4.0), (-22.0, 12.0)] {
        let seen = told(roll, pitch, pitch, roll);
        let [point, left, right] = place(&seen);
        assert!(near(point, [460.0, 285.0]), "{point:?}");
        assert!(near(left, [318.0, 314.5]) && near(right, [602.0, 314.5]));
        let wedges = areas(&seen, YELLOW);
        let foot = wedges[0].iter().map(|at| at[1]).fold(0.0, f32::max);
        assert!((foot - right[1]).abs() < 1.5);
    }
}

/// The whole symbol is drawn after the bars.
///
/// [2: AFC-083]
#[test]
fn the_bars_never_cover_the_symbol() {
    let seen = told(10.0, 2.0, 0.0, 0.0);
    let last = seen.iter().rposition(|one| one.colour == MAGENTA);
    let first = seen.iter().position(|one| one.colour == YELLOW);
    assert!(last.unwrap() < first.unwrap());
}

/// Their point goes along the scale of the pitch in level flight, and they turn round it.
///
/// [2: AFC-084]
#[test]
fn the_bars_go_up_for_a_higher_nose_and_bank_to_the_side_of_the_turn() {
    let [up, left, right] = place(&told(0.0, 7.0, 2.0, 0.0));
    assert!(near(
        up,
        [460.0, 285.0 - 384.0 * 5.0_f32.to_radians().tan()]
    ));
    assert!((left[1] - right[1]).abs() < 0.1);
    let [down, ..] = place(&told(0.0, -3.0, 2.0, 0.0));
    assert!(near([down[0], 570.0 - down[1]], up));
    // To the right, and what counts is how far the aircraft still is from it.
    let [point, left, right] = place(&told(25.0, 0.0, 0.0, 10.0));
    assert!(near(point, [460.0, 285.0]));
    let slope = ((right[1] - left[1]) / (right[0] - left[0])).atan();
    assert!((slope.to_degrees() - 15.0).abs() < 0.1, "{slope}");
    let [_, left, right] = place(&told(-15.0, 0.0, 0.0, 0.0));
    assert!(left[1] > right[1]);
}

/// [2: AFC-389]
#[test]
fn bars_that_are_far_away_stay_on_the_scale() {
    let point = |pitch_deg, pitch| place(&told(0.0, pitch_deg, pitch, 0.0))[0][1] - 285.0;
    assert!((point(30.0, -20.0) + 135.0).abs() < 0.1);
    assert!((point(-15.0, 30.0) - 75.0).abs() < 0.1);
    assert!((point(8.0, 0.0) + 53.97).abs() < 0.1);
}

/// [2: AFC-085]
#[test]
fn without_an_attitude_there_are_no_bars() {
    let display = FlightDisplay {
        autopilot: Autopilot {
            bars: Some(Commands::default()),
            ..Autopilot::default()
        },
        ..FlightDisplay::default()
    };
    assert!(areas(&instrument(&display, 1), MAGENTA).is_empty());
    assert!(areas(&instrument(&attitude(0.0, 0.0, 0.0), 1), MAGENTA).is_empty());
}
