// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the softkey of the alerts tells and does, and what the crew hears.
use super::*;
use crate::chimes::Chime;
use crate::flight_display::Window;
use crate::softkeys::levels::Look;

const HALF: Duration = Duration::from_millis(500);

impl Aircraft {
    /// The softkey of the alerts.
    fn key(&self) -> (&'static str, Look) {
        let unit = self.deck.flight_display().unwrap().unit;
        let [.., last] = unit.shown().softkeys;
        let last = last.unwrap();
        (last.label, last.look)
    }

    fn press(&mut self) {
        self.step(STEP, &[softkey(12)]);
    }

    /// Whether the window of the messages is open.
    fn is_open(&self) -> bool {
        let unit = self.deck.flight_display().unwrap().unit;
        matches!(unit.shown().window, Some(Window::Alerts(_)))
    }

    /// One in flight whose oil pressure and standby battery are bad from this step on.
    fn in_trouble() -> Self {
        let mut aircraft = Self::in_flight();
        aircraft.psi = is(0.0);
        aircraft.standby = is(-5.0);
        aircraft.step(STEP, &[]);
        aircraft
    }
}

/// [2: ANN-007] [2: ANN-008] [2: ANN-341]
#[test]
fn the_softkey_flashes_a_warning_and_then_a_caution_until_it_is_pressed() {
    let mut aircraft = Aircraft::in_flight();
    assert_eq!(aircraft.key(), ("Alerts", Look::Plain));
    aircraft = Aircraft::in_trouble();
    for (label, look) in [("WARNING", Look::Warning), ("CAUTION", Look::Caution)] {
        assert_eq!(aircraft.key(), (label, look));
        aircraft.step(HALF, &[]);
        assert_eq!(aircraft.key(), (label, Look::Plain));
        aircraft.step(HALF, &[]);
        aircraft.press();
        assert!(!aircraft.is_open(), "{label}");
    }
    // The alerts are still there, so the key is marked, and the next press opens the window.
    for _ in 0..2 {
        assert_eq!(aircraft.key(), ("Alerts", Look::Marked));
        aircraft.step(HALF, &[]);
    }
    aircraft.press();
    assert!(aircraft.is_open());
    aircraft.psi = is(70.0);
    aircraft.standby = is(1.0);
    aircraft.go(6);
    assert_eq!(aircraft.key(), ("Alerts", Look::Plain));
}

/// A press in the step in which an alert comes is for what the crew has seen before.
#[test]
fn a_press_does_not_acknowledge_what_comes_with_it() {
    let mut aircraft = Aircraft::in_flight();
    aircraft.psi = is(0.0);
    aircraft.press();
    assert_eq!(aircraft.waiting(), [Warning]);
    assert!(aircraft.is_open());
    // The window stays as it is while the key tells a warning.
    aircraft.press();
    assert_eq!(aircraft.waiting(), []);
    assert!(aircraft.is_open());
}

/// The key on the other display is none of the alerts.
#[test]
fn the_same_slot_of_the_other_display_acknowledges_nothing() {
    let mut aircraft = Aircraft::in_trouble();
    let mut hand = softkey(12);
    hand.on = Display::MultiFunction;
    aircraft.step(STEP, &[hand]);
    assert_eq!(aircraft.waiting(), [Warning, Caution]);
}

#[test]
fn a_warning_rings_until_it_is_acknowledged_and_a_caution_once() {
    let mut aircraft = Aircraft::in_flight();
    assert_eq!(aircraft.deck.sounds().chime, None);
    aircraft.standby = is(-5.0);
    aircraft.step(STEP, &[]);
    assert_eq!(aircraft.deck.sounds().chime, Some(Chime::Once));
    aircraft.step(STEP, &[]);
    assert_eq!(aircraft.deck.sounds().chime, None);
    aircraft.psi = is(0.0);
    for _ in 0..3 {
        aircraft.go(1);
        assert_eq!(aircraft.deck.sounds().chime, Some(Chime::Repeats));
    }
    aircraft.press();
    assert_eq!(aircraft.deck.sounds().chime, None);
    // One that ends rings no longer, though nobody has acknowledged it.
    aircraft.main = is(20.0);
    aircraft.step(STEP, &[]);
    assert_eq!(aircraft.deck.sounds().chime, Some(Chime::Repeats));
    aircraft.main = is(28.0);
    aircraft.go(6);
    assert_eq!(aircraft.deck.sounds().chime, None);
}

/// What was there when the power came makes no sound, and neither does a deck without power.
#[test]
fn there_is_no_chime_for_what_was_there_and_none_without_power() {
    let mut aircraft = Aircraft::new();
    aircraft.psi = is(0.0);
    aircraft.standby = is(-5.0);
    aircraft.step(STEP, &[]);
    assert_eq!(aircraft.causes().len(), 2);
    assert_eq!(aircraft.deck.sounds().chime, None);
    assert_eq!(aircraft.key(), ("Alerts", Look::Marked));
    let mut aircraft = Aircraft::in_trouble();
    aircraft.supplies = [0.0; 2];
    aircraft.step(STEP, &[]);
    assert_eq!(aircraft.deck.sounds().chime, None);
}

/// The window is on the flight display, and it is as it was when that gets its power back.
#[test]
fn the_flight_display_shows_the_alerts_again_when_it_has_power_again() {
    let mut aircraft = Aircraft::in_trouble();
    let lines = |aircraft: &Aircraft| {
        let unit = aircraft.deck.flight_display().unwrap().unit;
        let lines = unit.shown().crew.lines.into_iter().flatten();
        lines
            .map(|line| (line.words, line.is_acknowledged))
            .collect::<Vec<_>>()
    };
    let both = [("OIL PRESSURE", true), ("STBY BATT", false)];
    aircraft.press();
    assert_eq!(lines(&aircraft), both);
    aircraft.supplies = [0.0, 28.0];
    aircraft.step(STEP, &[]);
    aircraft.supplies = [28.0; 2];
    aircraft.step(STEP, &[]);
    assert_eq!(lines(&aircraft), both);
}
