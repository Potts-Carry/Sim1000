// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! When the message about a fault that a unit reports comes, and when it goes.

use super::*;
use crate::faults;

impl Aircraft {
    /// The heads of the messages in the window, from the top, with a star for the others.
    fn heads(&self) -> Vec<&'static str> {
        let window = self.deck.flight_display().unwrap().unit.shown().alerts();
        let heads = window.unwrap().all().map(|came| match came {
            Came::Fault(fault) => fault.head,
            _ => "*",
        });
        heads.collect()
    }

    fn reports(&mut self, heads: &[&str]) {
        let faults = Faults::of(|fault| heads.contains(&fault.head));
        self.deck.take_faults(faults);
        self.go(1);
    }
}

const COM: &str = "COM1 SERVICE";
const NAV: &str = "NAV2 SERVICE";

/// [2: ANN-352]
#[test]
fn a_fault_has_its_message_at_once_and_stays_as_long_as_it_is_reported() {
    let mut aircraft = Aircraft::new();
    aircraft.step(&[ALERTS]);
    aircraft.reports(&[COM]);
    assert!(aircraft.calls() && !aircraft.is_open());
    aircraft.reads_all();
    assert_eq!(aircraft.heads(), [COM]);
    // A second one does not bring back the first.
    aircraft.reports(&[COM, NAV]);
    assert!(aircraft.calls());
    aircraft.reads_all();
    assert_eq!(aircraft.heads(), [COM, NAV]);
    assert!(!aircraft.calls());
    // It is no longer reported, and was read: it leaves.
    aircraft.reports(&[NAV]);
    assert_eq!(aircraft.heads(), [NAV]);
    // The same fault once more is news.
    aircraft.reports(&[COM, NAV]);
    assert!(aircraft.calls());
    // One that the crew has not read waits, although it is over.
    aircraft.reports(&[]);
    assert!(aircraft.calls());
    assert_eq!(aircraft.heads(), [COM]);
    aircraft.reads_all();
    assert_eq!(aircraft.heads(), <[&str; 0]>::default());
}

/// [2: ANN-352] [2: ANN-344]
#[test]
fn the_faults_stand_behind_what_the_system_finds_itself() {
    let mut aircraft = Aircraft::new();
    aircraft.transponder.testing = Reading::told(true);
    aircraft.reports(&[NAV, COM]);
    aircraft.go(10);
    assert_eq!(aircraft.heads(), ["*", COM, NAV]);
    // Every one of them has a place, also when all come at once.
    aircraft.deck.take_faults(Faults::of(|_| true));
    aircraft.go(1);
    let heads = aircraft.heads();
    assert_eq!(heads.len(), faults::COUNT + 1);
    assert!(
        heads
            .into_iter()
            .skip(1)
            .eq(faults::all().map(|is| is.head))
    );
    // The crew comes to each of them, and to the last.
    for _ in 0..faults::COUNT {
        if aircraft.calls() {
            aircraft.step(&[ALERTS]);
        }
    }
    assert!(!aircraft.calls());
}

/// The softkey alone says that the crew has done with them, and only then do they go with their cause.
///
/// [2: ANN-343] [2: ANN-352]
#[test]
fn what_was_read_stays_when_another_window_takes_the_place() {
    const REFERENCES: Act = Act::Softkey(10);
    let mut aircraft = Aircraft::new();
    aircraft.transponder.testing = Reading::told(true);
    aircraft.reports(&[COM]);
    aircraft.go(4);
    // Without the last press, which would close the window.
    while aircraft.calls() {
        aircraft.step(&[ALERTS]);
    }
    assert!(aircraft.is_open());
    assert_eq!(aircraft.heads(), ["*", COM]);
    aircraft.step(&[REFERENCES]);
    assert!(!aircraft.is_open());
    aircraft.transponder.testing = Reading::told(false);
    aircraft.reports(&[]);
    aircraft.go(4);
    aircraft.step(&[ALERTS]);
    assert_eq!(aircraft.heads(), ["*", COM]);
    aircraft.step(&[ALERTS]);
    aircraft.step(&[ALERTS]);
    assert_eq!(aircraft.heads(), <[&str; 0]>::default());
}

/// [2: ANN-352]
#[test]
fn after_a_loss_of_power_and_with_a_new_flight_a_fault_is_news() {
    let mut aircraft = Aircraft::new();
    aircraft.reports(&[COM]);
    aircraft.step(&[ALERTS]);
    assert!(!aircraft.calls());
    aircraft.volts = 0.0;
    aircraft.go(20);
    assert!(aircraft.deck.flight_display().is_none());
    aircraft.volts = 28.0;
    aircraft.go(1);
    assert!(aircraft.calls());
    aircraft.step(&[ALERTS]);
    assert_eq!(aircraft.heads(), [COM]);
    assert!(!aircraft.calls());
    aircraft.deck.new_flight();
    aircraft.go(1);
    assert!(aircraft.calls());
}
