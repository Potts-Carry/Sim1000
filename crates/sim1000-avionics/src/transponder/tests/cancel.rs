// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Taking back a code that is being entered.

use super::*;

impl Flight {
    pub(super) fn does(&mut self, act: Act) {
        self.work(&[Hand {
            on: Display::Flight,
            act,
        }]);
    }

    pub(super) fn has_plan(&self) -> bool {
        let display = self.deck.flight_display().unwrap();
        display.unit.shown().plan().is_some()
    }
}

#[test]
fn a_code_that_lacks_digits_is_taken_back_and_the_former_one_is_there() {
    for act in [Act::Clear, Act::PushFms] {
        let mut flight = Flight::new();
        flight.does(Act::FlightPlan);
        flight.digits(&[1, 2]);
        assert_eq!(flight.shows(), [1, 2, 9, 9]);
        flight.does(act);
        assert_eq!(flight.shows(), [4, 5, 2, 1]);
        // The window stays, and what comes next begins a new code.
        assert!(flight.has_plan());
        flight.press(&[digit(3)]);
        assert_eq!(flight.shows(), [3, 9, 9, 9]);
        flight.does(act);
        flight.wait(TAKES_EFFECT + PATIENCE);
        assert!(flight.codes().is_empty());
    }
}

#[test]
fn a_code_that_is_whole_goes_on() {
    for act in [Act::Clear, Act::PushFms] {
        let mut flight = Flight::new();
        flight.digits(&[1, 2, 3, 4]);
        flight.does(act);
        flight.wait(TAKES_EFFECT + PATIENCE);
        assert_eq!(flight.codes(), [0o1234]);
    }
}
