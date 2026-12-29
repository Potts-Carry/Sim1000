// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew has seen of the messages when it presses the softkey.
use super::*;
use crate::alerts_window::LINES;

const REFERENCES: Act = Act::Softkey(10);

impl Aircraft {
    /// What the messages are about that stand in the window, and which of them is selected.
    fn in_sight(&self) -> (Vec<About>, About) {
        let window = self.deck.flight_display().unwrap().unit.shown().alerts();
        let window = window.unwrap();
        let all = self.told();
        let shown = all.iter().skip(window.above).take(LINES);
        (shown.copied().collect(), all[window.selected])
    }

    /// Closes the window that is open, of which all was read.
    fn closes(&mut self) {
        assert!(self.is_open() && !self.calls());
        self.step(&[ALERTS]);
        assert!(!self.is_open());
    }

    fn tests(&mut self, is_testing: bool) {
        self.transponder.testing = Reading::told(is_testing);
    }
}

/// One in whose window five messages were read.
fn with_five() -> Aircraft {
    let mut aircraft = Aircraft::new();
    aircraft.closes();
    aircraft.air.mach = Reading::no_data();
    aircraft.position = Some(Position {
        is_vouched_for: Reading::told(false),
        ..at(47.0, 8.0)
    });
    aircraft.falls_silent(UnitKind::Nav, 1);
    aircraft.tests(true);
    aircraft.go(8);
    aircraft
}

const FIVE: [About; 5] = [
    About::NoAirspeed,
    About::NotSure,
    About::RadioSilent(Which::First),
    About::TransponderTests,
    About::PathFailed,
];

/// [2: ANN-351]
#[test]
fn a_press_acknowledges_what_comes_into_sight_and_the_next_one_goes_on() {
    let mut aircraft = with_five();
    assert!(aircraft.calls());
    aircraft.step(&[ALERTS]);
    assert_eq!(aircraft.told(), FIVE);
    assert_eq!(aircraft.in_sight(), (FIVE[..3].into(), FIVE[0]));
    for _ in 0..5 {
        assert!(aircraft.calls());
        aircraft.go(1);
    }
    aircraft.step(&[ALERTS]);
    assert_eq!(aircraft.in_sight(), (FIVE[2..].into(), FIVE[3]));
    for _ in 0..5 {
        assert!(!aircraft.calls());
        aircraft.go(1);
    }
    aircraft.closes();
}

/// [2: ANN-351 limit]
#[test]
fn three_messages_are_read_with_one_press() {
    let mut aircraft = Aircraft::new();
    aircraft.closes();
    aircraft.air.mach = Reading::no_data();
    aircraft.heading.magnetometer = State::Failed(Failure::Told);
    aircraft.tests(true);
    aircraft.go(4);
    aircraft.step(&[ALERTS]);
    assert_eq!(aircraft.in_sight().0.len(), 3);
    assert!(!aircraft.calls());
}

/// The window stands at its end when a message comes that belongs above it.
///
/// [2: ANN-351]
#[test]
fn a_message_that_comes_out_of_sight_is_not_acknowledged_unread() {
    let mut aircraft = with_five();
    aircraft.step(&[ALERTS]);
    aircraft.step(&[Act::SmallFms(20)]);
    assert_eq!(aircraft.in_sight(), (FIVE[2..].into(), FIVE[4]));
    aircraft.step(&[ALERTS]);
    assert!(!aircraft.calls());
    aircraft.heading.magnetometer = State::Failed(Failure::Told);
    aircraft.go(4);
    assert!(aircraft.calls());
    assert!(!aircraft.in_sight().0.contains(&About::Magnetometer));
    aircraft.step(&[ALERTS]);
    let above = [About::Magnetometer, FIVE[0], FIVE[1]];
    assert_eq!(aircraft.in_sight(), (above.into(), About::Magnetometer));
    assert!(!aircraft.calls());
    aircraft.closes();
}

/// The five stay with their causes, and stand above the new one when the window is opened again.
///
/// [2: ANN-351]
#[test]
fn the_window_is_opened_at_the_message_that_calls() {
    let mut aircraft = with_five();
    aircraft.tests(false);
    aircraft.heading.magnetometer = State::Failed(Failure::Told);
    aircraft.go(4);
    aircraft.step(&[ALERTS]);
    aircraft.step(&[ALERTS]);
    aircraft.closes();
    aircraft.go(1);
    aircraft.tests(true);
    aircraft.go(4);
    assert!(aircraft.calls());
    aircraft.step(&[ALERTS]);
    let all = [&[About::Magnetometer][..], &FIVE].concat();
    assert_eq!(aircraft.told(), all);
    let last = (FIVE[2..].into(), About::TransponderTests);
    assert_eq!(aircraft.in_sight(), last);
    assert!(!aircraft.calls());
}

/// The crew scrolls the window to every message before it presses the softkey.
///
/// [2: ANN-351]
#[test]
fn what_the_knob_has_brought_into_sight_is_acknowledged_where_the_window_stands() {
    let mut aircraft = with_five();
    aircraft.step(&[ALERTS]);
    aircraft.step(&[Act::LargeFms(3)]);
    let scrolled = (FIVE[1..4].into(), FIVE[3]);
    assert_eq!(aircraft.in_sight(), scrolled);
    aircraft.step(&[Act::LargeFms(1)]);
    aircraft.step(&[Act::SmallFms(-3)]);
    let there = (FIVE[1..4].into(), FIVE[1]);
    assert_eq!(aircraft.in_sight(), there);
    assert!(aircraft.calls());
    aircraft.step(&[ALERTS]);
    assert_eq!(aircraft.in_sight(), there);
    assert!(!aircraft.calls());
}

/// Another window takes the place of this one before the crew has acknowledged what stood there last. It comes
/// into sight again.
///
/// [2: ANN-351]
#[test]
fn a_message_that_was_seen_calls_until_the_softkey_is_pressed() {
    let mut aircraft = with_five();
    aircraft.step(&[ALERTS]);
    aircraft.step(&[Act::SmallFms(20)]);
    assert_eq!(aircraft.in_sight(), (FIVE[2..].into(), FIVE[4]));
    aircraft.step(&[REFERENCES]);
    let shown = aircraft.deck.flight_display().unwrap().unit.shown();
    assert!(shown.references().is_some() && aircraft.calls());
    aircraft.step(&[ALERTS]);
    assert_eq!(aircraft.in_sight(), (FIVE[2..].into(), FIVE[3]));
    assert!(!aircraft.calls());
}

/// The softkey alone says that the crew has done with it.
///
/// [2: ANN-343]
#[test]
fn another_window_leaves_a_message_that_was_read_and_whose_cause_is_over() {
    let mut aircraft = Aircraft::new();
    aircraft.tests(true);
    aircraft.go(4);
    aircraft.step(&[ALERTS]);
    assert!(aircraft.is_open() && !aircraft.calls());
    aircraft.tests(false);
    aircraft.go(5);
    aircraft.step(&[REFERENCES]);
    assert!(!aircraft.is_open());
    aircraft.step(&[ALERTS]);
    assert_eq!(aircraft.told(), [About::TransponderTests]);
    assert!(!aircraft.calls());
    aircraft.step(&[ALERTS]);
    aircraft.step(&[ALERTS]);
    assert_eq!(aircraft.told(), []);
}

/// Those that were read go with their causes, and the open window does not stand behind the last one.
#[test]
fn a_list_that_becomes_shorter_stays_in_sight() {
    let mut aircraft = with_five();
    aircraft.step(&[ALERTS]);
    aircraft.step(&[ALERTS]);
    aircraft.closes();
    aircraft.step(&[ALERTS, Act::SmallFms(9)]);
    assert_eq!(aircraft.in_sight(), (FIVE[2..].into(), FIVE[4]));
    aircraft.air.mach = is(0.2);
    aircraft.position = Some(at(47.0, 8.0));
    aircraft.tests(false);
    aircraft.silent = None;
    aircraft.go(1);
    assert_eq!(
        aircraft.in_sight(),
        ([About::PathFailed].into(), About::PathFailed)
    );
}
