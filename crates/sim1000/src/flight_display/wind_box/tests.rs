// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::flight_display::Outside;
use sim1000_avionics::wind_box::WindBox;

use super::*;
use crate::seen::{Seen, areas, instrument, texts};

const SCENE: usize = 15;

/// The box with a wind from there that carries the aircraft so far ahead and to the right.
fn told(form: Form, from: f64, [ahead, right]: [f64; 2], is_unusual: bool) -> Vec<Seen> {
    let wind = Wind {
        from: Bearing(from),
        speed: Knots(ahead.hypot(right)),
        ahead: Knots(ahead),
        right: Knots(right),
    };
    with(form, Some(wind), is_unusual)
}

fn with(form: Form, wind: Option<Wind>, is_unusual: bool) -> Vec<Seen> {
    let display = FlightDisplay {
        outside: Outside {
            wind: Some(WindBox {
                form,
                wind: wind.map(Placed::Measured),
            }),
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

/// From the middle of each arrow to its tip.
fn ways(seen: &[Seen]) -> Vec<[f32; 2]> {
    let heads = areas(seen, WHITE)
        .into_iter()
        .filter(|area| area.len() == 3);
    let shafts = areas(seen, WHITE)
        .into_iter()
        .filter(|area| area.len() == 4);
    let pairs = shafts.zip(heads);
    let ways = pairs.map(|(shaft, head)| {
        let tail = [
            (shaft[0][0] + shaft[3][0]) / 2.0,
            (shaft[0][1] + shaft[3][1]) / 2.0,
        ];
        [head[0][0] - tail[0], head[0][1] - tail[1]].map(|part| (part * 10.0).round() / 10.0)
    });
    ways.collect()
}

/// [2: PFD-169]
#[test]
fn the_first_form_has_an_arrow_and_figures_for_each_part() {
    let seen = told(Form::Parts, 74.0, [-27.2, 6.8], false);
    assert_eq!(words(&seen), ["27", "7"]);
    // Down against the nose, and to the right from the left.
    assert_eq!(ways(&seen), [[0.0, 23.8], [23.8, 0.0]]);
    let seen = told(Form::Parts, 74.0, [12.0, -3.0], false);
    assert_eq!(words(&seen), ["12", "3"]);
    assert_eq!(ways(&seen), [[0.0, -23.8], [-23.8, 0.0]]);
}

/// [2: PFD-170]
#[test]
fn the_second_form_has_one_arrow_and_the_speed() {
    let seen = told(Form::Speed, 74.0, [-24.0, 18.0], false);
    assert_eq!(words(&seen), ["30"]);
    // Three, four and five of the length.
    assert_eq!(ways(&seen), [[14.3, 19.0]]);
}

/// [2: PFD-171] [2: PFD-262]
#[test]
fn the_third_form_has_the_direction_too() {
    for (from, written) in [
        (74.4, "074°"),
        (0.2, "360°"),
        (359.7, "360°"),
        (0.6, "001°"),
    ] {
        let seen = told(Form::Whole, from, [-28.0, 0.0], false);
        assert_eq!(words(&seen), [written, "28", "KT"]);
        assert_eq!(ways(&seen), [[0.0, 23.8]]);
    }
}

/// [2: PFD-172 invalid]
#[test]
fn a_wind_that_cannot_be_told_is_said_in_every_form() {
    for form in [Form::Parts, Form::Speed, Form::Whole] {
        let seen = with(form, None, false);
        assert_eq!(words(&seen), ["NO WIND", "DATA"]);
        assert!(ways(&seen).is_empty());
    }
}

/// [2: PFD-262]
#[test]
fn a_calm_has_no_arrow() {
    let seen = told(Form::Speed, 10.0, [0.3, 0.3], false);
    assert_eq!(words(&seen), ["0"]);
    assert!(ways(&seen).is_empty());
    let seen = told(Form::Parts, 10.0, [0.3, -9.0], false);
    assert_eq!(words(&seen), ["0", "9"]);
    assert_eq!(ways(&seen), [[-23.8, 0.0]]);
    let seen = told(Form::Parts, 10.0, [9.0, 0.3], false);
    assert_eq!(words(&seen), ["9", "0"]);
    assert_eq!(ways(&seen), [[0.0, -23.8]]);
}

/// [2: PFD-215] [2: PFD-168]
#[test]
fn there_is_no_box_when_nobody_wants_it_or_at_an_unusual_attitude() {
    assert!(instrument(&FlightDisplay::default(), SCENE).is_empty());
    assert!(told(Form::Whole, 74.0, [-28.0, 0.0], true).is_empty());
}
