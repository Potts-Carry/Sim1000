// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::{Knots, Reading};
use sim1000_avionics::flight_display::{FlightDisplay, Settings};

use super::*;
use crate::seen::{Seen, areas, instrument, is, words};

const fn set(knots: u16, is_on: bool) -> Reference {
    Reference { knots, is_on }
}

const ALL: [Reference; SPEEDS] = [set(68, true), set(55, true), set(62, true), set(74, true)];

fn told(airspeed: Reading<Knots>, speeds: [Reference; SPEEDS]) -> Vec<Seen> {
    let display = FlightDisplay {
        airspeed,
        settings: Settings {
            speeds,
            ..Settings::default()
        },
        ..FlightDisplay::default()
    };
    instrument(&display, 2)
}

/// The letters of the flags with the heights of their tips.
fn flags(seen: &[Seen]) -> Vec<(String, f32)> {
    let all = areas(seen, POINTER).into_iter();
    let tips = all.filter(|corners| corners[0][0] == 246.5);
    let letters = words(seen, CYAN)
        .into_iter()
        .filter(|(_, [x, _])| *x > 246.5);
    letters
        .zip(tips)
        .map(|((letter, [_, y]), corners)| {
            assert_eq!(y, corners[0][1]);
            (letter, y)
        })
        .collect()
}

/// [2: PFD-021 normal] [2: PFD-023] [2: PFD-024] [2: PFD-025] [2: PFD-026]
#[test]
fn each_speed_has_its_letter_at_its_place_beside_the_tape() {
    let seen = told(is(70.0), ALL);
    let mut found = flags(&seen);
    found.sort_by(|a, b| a.0.cmp(&b.0));
    let at = |knots: f32| 285.0 - (knots - 70.0) * 340.0 / 60.0;
    let wanted = [("G", 68.0), ("R", 55.0), ("X", 62.0), ("Y", 74.0)];
    assert_eq!(found.len(), wanted.len());
    for ((letter, y), (name, knots)) in found.iter().zip(wanted) {
        assert_eq!(letter, name);
        assert!((y - at(knots)).abs() < 0.01, "{letter}: {y}");
    }
}

/// [2: PFD-021 limit] [2: PFD-255]
#[test]
fn one_that_is_off_or_out_of_view_has_no_flag() {
    let letters = |seen: &[Seen]| -> Vec<String> {
        flags(seen).into_iter().map(|(letter, _)| letter).collect()
    };
    let some = [set(68, true), set(55, false), set(62, true), set(74, false)];
    assert_eq!(letters(&told(is(70.0), some)), ["G", "X"]);
    assert_eq!(letters(&told(is(100.0), ALL)), ["Y"]);
    assert_eq!(letters(&told(is(104.0), ALL)), ["Y"]);
    assert!(letters(&told(is(104.1), ALL)).is_empty());
    assert_eq!(letters(&told(is(25.0), ALL)), ["R"]);
    assert!(letters(&told(is(24.9), ALL)).is_empty());
}

/// [2: PFD-021 failure] [2: PFD-255]
#[test]
fn without_an_airspeed_there_are_neither_flags_nor_a_list() {
    let seen = told(Reading::no_data(), ALL);
    assert!(words(&seen, CYAN).is_empty());
}

/// [2: PFD-022 normal] [2: PFD-022 limit] [2: PFD-255]
#[test]
fn below_the_scale_those_that_are_on_are_listed_from_the_highest() {
    let list = |speeds| {
        let seen = told(is(19.9), speeds);
        let mut flags = flags(&seen);
        let figures = words(&seen, CYAN).into_iter();
        let mut figures: Vec<_> = figures.filter(|(_, [x, _])| *x < 246.5).collect();
        flags.sort_by(|a, b| a.1.total_cmp(&b.1));
        figures.sort_by(|a, b| a.1[1].total_cmp(&b.1[1]));
        let pairs = figures.into_iter().zip(flags);
        pairs
            .map(|((figure, [_, y]), (letter, there))| {
                assert_eq!(y, there);
                (figure, letter, y)
            })
            .collect::<Vec<_>>()
    };
    let line = |figure: &str, letter: &str, y| (figure.to_owned(), letter.to_owned(), y);
    let all = [
        line("74", "Y", 383.0),
        line("68", "G", 403.0),
        line("62", "X", 423.0),
        line("55", "R", 443.0),
    ];
    assert_eq!(list(ALL), all);
    // The order is that of the speeds and not that of the window.
    let other = [set(68, false), set(80, true), set(62, false), set(74, true)];
    assert_eq!(
        list(other),
        [line("80", "R", 423.0), line("74", "Y", 443.0)]
    );
    // On the scale there is no list.
    let seen = told(is(20.0), ALL);
    assert!(words(&seen, CYAN).is_empty());
}
