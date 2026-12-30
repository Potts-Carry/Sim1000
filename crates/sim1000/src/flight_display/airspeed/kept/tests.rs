// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim1000_avionics::autopilot::{Active, Autopilot, Look, Modes};
use sim1000_avionics::flight_display::FlightDisplay;

use avionics_afcs::modes::Vertical;
use avionics_afcs::shown::Reference;

use super::*;
use crate::colours::RIM;
use crate::seen::{Seen, Shape, areas, instrument, is, texts};

/// The instrument at this speed, with an autopilot that keeps one, or says that a limit is reached.
fn told(speed: f64, sign: Option<AirspeedSign>, kept: Option<f64>) -> Vec<Seen> {
    let (mode, look) = (Vertical::Airspeed, Look::Steady);
    let display = FlightDisplay {
        airspeed: is(speed),
        autopilot: Autopilot {
            modes: Modes {
                vertical: kept.map(|_| Active { mode, look }),
                reference: kept.map(Reference::Airspeed),
                ..Modes::default()
            },
            airspeed: sign,
            ..Autopilot::default()
        },
        ..FlightDisplay::default()
    };
    instrument(&display, 2)
}

/// The heights of the middles of the bugs on the tape: each has two halves that meet there.
fn on_tape(seen: &[Seen]) -> Vec<f32> {
    let halves = areas(seen, CYAN).into_iter();
    let mut out: Vec<f32> = halves
        .filter(|corners| corners[0][0] > 220.0)
        .map(|corners| corners[0][1])
        .collect();
    out.dedup();
    out
}

/// Right over the tape, as wide as that: 02177-03b#fig-7-9.
///
/// [2: AFC-115]
#[test]
fn the_airspeed_that_is_kept_stands_over_the_tape_and_has_a_bug_on_it() {
    let seen = told(110.0, Some(AirspeedSign::Kept(128.0)), Some(128.0));
    let said = texts(&seen, CYAN);
    let words: Vec<_> = said.iter().map(|(word, _)| word.as_str()).collect();
    assert_eq!(words.concat(), "128KT");
    assert!(said.iter().all(|(_, [_, y])| PLACE.y < *y && *y < FIELD.y));
    assert_eq!(
        (PLACE.x, PLACE.w, PLACE.bottom()),
        (FIELD.x, FIELD.w, FIELD.y)
    );
    // 60 kt fill the 340 units of the tape.
    let [bug] = on_tape(&seen)[..] else {
        panic!("one bug");
    };
    assert!((bug - (285.0 - 18.0 * 340.0 / 60.0)).abs() < 0.1, "{bug}");
}

/// [2: AFC-115]
#[test]
fn the_bug_of_an_airspeed_beyond_the_view_stays_at_the_edge() {
    let bug = |speed| on_tape(&told(speed, Some(AirspeedSign::Kept(128.0)), Some(128.0)))[0];
    assert_eq!((bug(60.0), bug(190.0)), (FIELD.y, FIELD.bottom()));
}

/// [2: AFC-115 limit]
#[test]
fn an_airspeed_of_nothing_has_no_sign() {
    for nothing in [-0.0, -0.4] {
        let seen = told(110.0, Some(AirspeedSign::Kept(nothing)), None);
        let words = texts(&seen, CYAN).into_iter();
        assert_eq!(words.map(|(word, _)| word).collect::<String>(), "0KT");
    }
}

/// The box and the tape are one plate, whose round corner is that of the upper one: 02177-03b#fig-7-9.
///
/// [2: AFC-115]
#[test]
fn the_corner_of_the_tape_is_round_only_where_nothing_stands_on_it() {
    let kept = Some(AirspeedSign::Kept(128.0));
    for (sign, is_round) in [
        (None, true),
        (Some(AirspeedSign::TooFast), true),
        (kept, false),
    ] {
        let seen = told(110.0, sign, None);
        let corner = |points: &[[f32; 2]]| points.contains(&[FIELD.x, FIELD.y]);
        let edge = seen.iter().any(|one| match &one.shape {
            Shape::Line(points, _) => one.colour == RIM && corner(points),
            _ => false,
        });
        let ground = seen.iter().any(|one| match &one.shape {
            // The box ends in the same corner, and lies above it.
            Shape::Area(points) => corner(points) && points.iter().all(|at| at[1] >= FIELD.y),
            _ => false,
        });
        assert_eq!((edge, ground), (!is_round, !is_round), "{sign:?}");
    }
}

/// [2: AFC-115]
#[test]
fn no_airspeed_that_is_kept_leaves_the_place_above_the_tape_empty() {
    let seen = told(110.0, None, None);
    assert!(areas(&seen, CYAN).is_empty() && texts(&seen, CYAN).is_empty());
    let above = |one: &[f32; 2]| one[1] < FIELD.y - 1.0;
    let grounds = areas(&seen, BOX);
    assert!(!grounds.iter().flatten().any(above));
}

/// The plate is 87 by 30 units, on top of the tape: 02177-03b#fig-7-30. The bug stays while it is there.
///
/// [2: AFC-220, AFC-221, AFC-223]
#[test]
fn a_limit_is_said_in_black_on_amber_over_the_tape() {
    for (sign, word) in [
        (AirspeedSign::TooFast, "MAXSPD"),
        (AirspeedSign::TooSlow, "MINSPD"),
    ] {
        let seen = told(110.0, Some(sign), Some(128.0));
        let words = texts(&seen, BLACK).into_iter();
        let mut above = words.filter(|(_, [_, y])| *y < FIELD.y);
        let (said, [x, y]) = above.next().unwrap();
        assert_eq!((said.as_str(), x), (word, FIELD.centre().x));
        assert!((y - 99.75).abs() < 0.1);
        // The range of caution has the same colour, on the tape.
        let plates = areas(&seen, AMBER).into_iter();
        let above = |corners: &Vec<[f32; 2]>| corners.iter().all(|at| at[1] <= FIELD.y);
        assert_eq!(plates.filter(above).count(), 1);
        assert!(texts(&seen, CYAN).is_empty());
        assert_eq!(on_tape(&seen).len(), 1);
    }
    assert!((WARNED.w - 87.0).abs() <= 1.0 && (WARNED.h - 30.0).abs() <= 1.0);
    assert_eq!(WARNED.bottom(), FIELD.y);
}
