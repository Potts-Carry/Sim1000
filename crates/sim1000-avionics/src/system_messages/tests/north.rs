// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The directions that count from true north when the power comes.
use super::*;
use crate::setup::Setup;

impl Aircraft {
    /// The crew has the directions count from this north.
    fn counts_from(&mut self, north: North) {
        let mut units = self.deck.setup().units;
        units.north = north;
        let setup = Setup {
            units,
            ..*self.deck.setup()
        };
        self.deck.take_setup(setup);
    }

    fn loses_power(&mut self) {
        self.volts = 0.0;
        self.go(20);
        assert!(self.deck.flight_display().is_none());
        self.volts = 28.0;
        self.go(1);
        self.step(&[ALERTS]);
    }
}

/// [2: ANN-241]
#[test]
fn directions_that_count_from_true_north_since_the_power_came_are_told() {
    let mut aircraft = Aircraft::new();
    aircraft.go(10);
    // What the crew has just chosen itself is no news to it.
    aircraft.counts_from(North::True);
    aircraft.go(10);
    assert_eq!(aircraft.told(), []);
    aircraft.loses_power();
    aircraft.go(10);
    assert_eq!(aircraft.told(), [About::NotMagnetic]);
    assert!(aircraft.calls());
    aircraft.reads_all();
    assert_eq!(aircraft.told(), [About::NotMagnetic]);
    // It goes with its cause, and does not come again when the crew chooses true north once more.
    aircraft.counts_from(North::Magnetic);
    aircraft.go(1);
    aircraft.counts_from(North::True);
    aircraft.reads_all();
    aircraft.go(10);
    assert_eq!(aircraft.told(), []);
    aircraft.loses_power();
    aircraft.go(10);
    assert_eq!(aircraft.told(), [About::NotMagnetic]);
}

/// [2: ANN-241 normal]
#[test]
fn directions_that_count_from_magnetic_north_are_not_told() {
    let mut aircraft = Aircraft::new();
    aircraft.loses_power();
    aircraft.go(10);
    assert_eq!(aircraft.told(), []);
}
