// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use core::time::Duration;

use super::status_box::shown;
use super::*;
use crate::integrity::Integrity;

/// For how long this is said from the next step on.
fn stays(flight: &mut Flight, integrity: Integrity) -> Duration {
    assert_eq!(shown(flight).integrity, integrity);
    let from = flight.now;
    while shown(flight).integrity == integrity {
        assert!(flight.now.since(from).unwrap() < Duration::from_secs(60));
    }
    flight.now.since(from).unwrap()
}

/// [2: SYS-086 failure] [2: PFD-199]
#[test]
fn the_loss_of_the_position_is_told_until_it_is_back_and_its_return_for_five_seconds() {
    let mut flight = Flight::new(&[&corner]);
    let there = flight.at;
    for _ in 0..2 {
        flight.at = None;
        for _ in 0..200 {
            assert_eq!(shown(&mut flight).integrity, Integrity::Lost);
        }
        flight.at = there;
        let told = stays(&mut flight, Integrity::Restored);
        assert_eq!(told, Duration::from_secs(5));
        for _ in 0..200 {
            assert_eq!(shown(&mut flight).integrity, Integrity::Normal);
        }
    }
}

/// [2: PFD-199 limit]
#[test]
fn one_that_is_lost_again_is_told_anew() {
    let mut flight = Flight::new(&[&corner]);
    let there = flight.at;
    assert_eq!(shown(&mut flight).integrity, Integrity::Restored);
    flight.at = None;
    assert_eq!(shown(&mut flight).integrity, Integrity::Lost);
    flight.at = there;
    let told = stays(&mut flight, Integrity::Restored);
    assert_eq!(told, Duration::from_secs(5));
}

/// Once it is told, a clock that is set back does not bring it again, and one that is set back meanwhile
/// begins the five seconds anew.
#[test]
fn a_clock_that_is_set_back_brings_no_sign() {
    let mut flight = Flight::new(&[&corner]);
    let set_back = |flight: &mut Flight| {
        let event = flight
            .events
            .happen(Time::START, Of::Deck, Happening::ClockSet);
        flight.deck.hear(&event).unwrap();
        flight.now = Time::START;
    };
    for _ in 0..100 {
        assert_eq!(shown(&mut flight).integrity, Integrity::Restored);
    }
    set_back(&mut flight);
    let told = stays(&mut flight, Integrity::Restored);
    assert!(told <= Duration::from_secs(5), "{told:?}");
    for _ in 0..100 {
        assert_eq!(shown(&mut flight).integrity, Integrity::Normal);
    }
    set_back(&mut flight);
    for _ in 0..600 {
        assert_eq!(shown(&mut flight).integrity, Integrity::Normal);
    }
}
