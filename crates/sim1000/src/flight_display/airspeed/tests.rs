// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::{Failure, Reading};
use sim_glass::Rgba8;
use sim1000_avionics::flight_display::FlightDisplay;

use super::*;
use crate::colours;
use crate::seen::{Seen, areas, crossed, instrument, is, lines, words};

fn told(airspeed: Reading<Knots>) -> Vec<Seen> {
    let display = FlightDisplay {
        airspeed,
        ..FlightDisplay::default()
    };
    instrument(&display, 2)
}

/// The ticks that are this long, as their speeds, from the lowest. 60 kt fill the 340 units of the tape.
fn ticks(speed: f64, long: f32) -> Vec<f32> {
    let all = lines(&told(is(speed)), WHITE, 2.0).into_iter();
    let these = all.filter(|[a, b]| ((a[0] - b[0]).abs() - long).abs() < 0.1);
    let mut out: Vec<f32> = these
        .map(|[a, _]| speed as f32 + (285.0 - a[1]) * 60.0 / 340.0)
        .map(|speed| (speed * 10.0).round() / 10.0)
        .collect();
    out.sort_by(f32::total_cmp);
    out
}

/// [2: PFD-013, PFD-014 normal]
#[test]
fn sixty_knots_are_in_view_with_a_long_tick_each_ten_and_a_short_one_between() {
    assert_eq!(
        ticks(123.0, 17.5),
        [100.0, 110.0, 120.0, 130.0, 140.0, 150.0]
    );
    assert_eq!(ticks(123.0, 9.5), [95.0, 105.0, 115.0, 125.0, 135.0, 145.0]);
    // Both ends of the view.
    assert_eq!(ticks(120.0, 17.5).first(), Some(&90.0));
    assert_eq!(ticks(120.0, 17.5).last(), Some(&150.0));
}

/// [2: PFD-013 normal]
#[test]
fn each_long_tick_has_its_figure() {
    let seen = told(is(120.0));
    let labels = words(&seen, FIGURES);
    let figures: Vec<_> = labels.iter().map(|(figure, _)| figure.as_str()).collect();
    assert_eq!(figures, ["90", "100", "110", "120", "130", "140", "150"]);
    for (figure, [_, y]) in &labels {
        let speed: f32 = figure.parse().unwrap();
        assert!((y - (285.0 - (speed - 120.0) * 340.0 / 60.0)).abs() < 0.1);
    }
}

/// [2: PFD-014 limit] [2: PFD-234]
#[test]
fn the_indication_starts_at_twenty_knots() {
    let held = |speed: f64| -> Vec<String> {
        let words = words(&told(is(speed)), WHITE).into_iter();
        let here = words.filter(|(_, [_, y])| (y - 285.0).abs() < 0.1);
        here.map(|(word, _)| word).collect()
    };
    assert_eq!(held(20.0), ["0", "2"]);
    for below in [19.9, 0.0, -3.0] {
        assert_eq!(held(below), ["---"], "{below}");
        // The tape stands at its beginning.
        assert_eq!(ticks(below, 17.5).len(), 4);
        let lowest = words(&told(is(below)), FIGURES);
        let (figure, [_, y]) = lowest.first().unwrap();
        assert!(figure == "20" && (y - 285.0).abs() < 0.1, "{figure} {y}");
    }
    // Nothing is marked below the beginning.
    assert_eq!(ticks(25.0, 17.5).first(), Some(&20.0));
    assert_eq!(ticks(25.0, 9.5).first(), Some(&25.0));
}

/// [2: PFD-013, PFD-015 normal]
#[test]
fn white_figures_roll_in_the_black_pointer() {
    let seen = told(is(119.5));
    let body = areas(&seen, colours::POINTER);
    assert!(body.contains(&vec![[227.5, 278.5], [236.7, 285.0], [227.5, 291.5]]));
    let shown = words(&seen, WHITE);
    let place = |figure: &str| {
        let mut all = shown.iter().filter(|(word, _)| word == figure);
        all.next().map(|(_, at)| *at)
    };
    // Half way from 119 to 120 the lowest wheel and the one beside it both stand between two figures.
    let [nine, zero] = ["9", "0"].map(|figure| place(figure).unwrap());
    assert!((nine[1] - 285.0 - 29.7 / 2.0).abs() < 0.1);
    assert!((285.0 - zero[1] - 29.7 / 2.0).abs() < 0.1);
    let two = place("2").unwrap();
    assert!((285.0 - two[1] - 25.7 / 2.0).abs() < 0.1);
    assert!(two[0] < nine[0]);
}

/// [2: SYS-087 failure]
#[test]
fn without_an_airspeed_a_red_cross_lies_over_the_tape() {
    let gone = |seen: &[Seen]| crossed(seen, [154.5, 115.0], [240.5, 455.0]);
    assert!(gone(&told(Reading::failed(Failure::Told))));
    assert!(gone(&told(Reading::no_data())));
    assert!(!gone(&told(is(120.0))));
    // The ticks stay, those of a tape that is full of them.
    let dim = lines(&told(Reading::no_data()), Rgba8::rgb(191, 127, 127), 2.0);
    assert_eq!(dim.len(), 13);
}

/// [2: SYS-087, PFD-236 invalid]
#[test]
fn a_speed_that_the_counter_cannot_hold_is_crossed_out() {
    let gone = |speed: f64| crossed(&told(is(speed)), [154.5, 115.0], [240.5, 455.0]);
    assert!(!gone(999.0));
    for speed in [999.1, 1_120.0, 1e300, -1_120.0] {
        assert!(gone(speed), "{speed}");
    }
}
