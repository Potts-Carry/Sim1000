// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! How an alert ends, and what becomes of it without its sensor.
use avionics_base::readings::Failure;

use super::*;

/// [2: ANN-336 limit]
#[test]
fn an_alert_ends_once_its_value_was_good_for_five_seconds() {
    let mut aircraft = Aircraft::in_flight();
    aircraft.main = is(24.4);
    aircraft.step(STEP, &[]);
    let came = aircraft.now;
    // At the limit it does not come and go.
    for value in [24.5, 24.4, 24.5] {
        aircraft.main = is(value);
        aircraft.go(4);
        let all: Vec<_> = aircraft.deck.crew_alerts().all().collect();
        assert_eq!((all.len(), all[0].since), (1, came), "{value}");
    }
    aircraft.go(1);
    assert_eq!(aircraft.causes(), [LowVolts]);
    aircraft.go(1);
    assert_eq!(aircraft.causes(), []);
    aircraft.main = is(24.4);
    aircraft.step(STEP, &[]);
    assert_eq!(aircraft.waiting(), [Warning]);
}

/// A voltage cannot be too low and too high.
///
/// [2: ANN-336]
#[test]
fn a_voltage_that_is_too_high_ends_the_alert_for_one_that_is_too_low() {
    let mut aircraft = Aircraft::in_flight();
    for (volts, cause) in [(20.0, LowVolts), (33.0, HighVolts), (20.0, LowVolts)] {
        aircraft.main = is(volts);
        aircraft.step(STEP, &[]);
        assert_eq!(aircraft.causes(), [cause], "{volts}");
        assert_eq!(aircraft.deck.crew_alerts().came(), Some(Warning));
        aircraft.go(6);
        assert_eq!(aircraft.causes(), [cause], "{volts}");
    }
}

/// [2: ANN-334 limit]
#[test]
fn a_tank_is_no_longer_low_after_a_minute() {
    let mut aircraft = Aircraft::new();
    aircraft.left = is(2.0 * GALLON_LB);
    aircraft.step(STEP, &[]);
    aircraft.left = is(6.0 * GALLON_LB);
    aircraft.step(STEP, &[]);
    aircraft.go(59);
    assert_eq!(aircraft.causes(), [LowFuelLeft]);
    aircraft.go(1);
    assert_eq!(aircraft.causes(), []);
}

/// [2: ANN-046 invalid]
#[test]
fn a_value_that_is_lost_brings_no_alert_and_ends_none() {
    let mut aircraft = Aircraft::in_flight();
    let lose = |aircraft: &mut Aircraft, failed: bool| {
        fn lost<T: Quantity>(failed: bool) -> Reading<T> {
            if failed {
                Reading::failed(Failure::Told)
            } else {
                Reading::measured(f64::NAN, Range::new(0.0, 1.0).unwrap())
            }
        }
        aircraft.psi = lost(failed);
        aircraft.left = lost(failed);
        aircraft.right = lost(failed);
        aircraft.main = lost(failed);
        aircraft.standby = lost(failed);
    };
    for failed in [false, true] {
        lose(&mut aircraft, failed);
        aircraft.go(70);
        assert_eq!(aircraft.causes(), [], "{failed}");
    }
    let mut low = Aircraft::in_flight();
    low.psi = is(10.0);
    low.left = is(0.0);
    low.main = is(20.0);
    low.standby = is(-5.0);
    low.go(61);
    let all = [LowFuelLeft, StandbyBattery];
    let there = low.causes();
    assert!(all.iter().all(|cause| there.contains(cause)) && there.len() == 4);
    for failed in [false, true] {
        lose(&mut low, failed);
        low.go(70);
        assert_eq!(low.causes(), there, "{failed}");
    }
    // They were there all the time, so that they are still low is nothing new.
    low.psi = is(10.0);
    low.step(STEP, &[]);
    assert_eq!(low.deck.crew_alerts().came(), None);
}

/// While its sensor tells nothing, a tank is not known to be low: the minute begins anew.
#[test]
fn a_value_that_is_lost_does_not_count_for_the_minute() {
    let mut aircraft = Aircraft::in_flight();
    for _ in 0..3 {
        aircraft.left = is(0.0);
        aircraft.go(40);
        aircraft.left = Reading::no_data();
        aircraft.go(1);
    }
    assert_eq!(aircraft.causes(), []);
}

/// [2: ANN-046 failure]
#[test]
fn without_the_unit_that_hears_the_sensors_there_is_none_of_their_alerts() {
    let mut aircraft = Aircraft::in_flight();
    aircraft.psi = is(0.0);
    aircraft.main = is(20.0);
    aircraft.step(STEP, &[]);
    assert_eq!(aircraft.waiting(), [Warning, Warning]);
    for how in [Interface::Gone, Interface::Faulty] {
        aircraft.interface = how;
        aircraft.go(2);
        assert_eq!(aircraft.causes(), []);
        aircraft.interface = Interface::Works;
        aircraft.step(STEP, &[]);
        assert_eq!(aircraft.waiting(), [Warning, Warning], "they are new");
    }
    // One that falls silent has failed after four seconds.
    aircraft.interface = Interface::Silent(aircraft.now);
    aircraft.go(3);
    assert_eq!(aircraft.causes().len(), 2);
    aircraft.go(2);
    assert_eq!(aircraft.causes(), []);
}

/// A clock that is set does not make a minute of a moment.
#[test]
fn a_clock_that_is_set_does_not_count_as_time_that_has_passed() {
    let mut aircraft = Aircraft::in_flight();
    aircraft.left = is(0.0);
    aircraft.go(30);
    for to in [Time::from_micros(1), Time::from_micros(9_000_000_000)] {
        let event = aircraft.events.happen(to, Of::Deck, Happening::ClockSet);
        aircraft.deck.hear(&event).unwrap();
        aircraft.now = to;
        aircraft.go(10);
        assert_eq!(aircraft.causes(), []);
    }
    // Of each stretch the first step has no time before it: 29, 9 and 9 seconds were counted.
    aircraft.go(12);
    assert_eq!(aircraft.causes(), []);
    aircraft.go(1);
    assert_eq!(aircraft.causes(), [LowFuelLeft]);
}

/// What was asked of the crew before an event is not asked after it, and the alert still waits.
#[test]
fn an_event_ends_what_has_just_come() {
    let mut aircraft = Aircraft::in_flight();
    aircraft.psi = is(0.0);
    aircraft.step(STEP, &[]);
    assert_eq!(aircraft.deck.crew_alerts().came(), Some(Warning));
    let event = aircraft
        .events
        .happen(aircraft.now, Of::Deck, Happening::Rewind);
    aircraft.deck.hear(&event).unwrap();
    assert_eq!(aircraft.deck.crew_alerts().came(), None);
    assert_eq!(aircraft.waiting(), [Warning]);
}
