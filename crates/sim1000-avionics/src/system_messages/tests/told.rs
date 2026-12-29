// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What one unit says belongs to its own message, and to no other.
use super::*;
use crate::integrity::Integrity;

impl Aircraft {
    fn integrity(&self) -> Integrity {
        let shown = self.deck.flight_display().unwrap().unit.shown();
        shown.navigation.integrity
    }
}

/// The sign beside the compass and the message go by the same word of the receiver.
///
/// [2: PFD-291] [2: PFD-198 failure] [2: ANN-187]
#[test]
fn a_place_that_its_receiver_does_not_vouch_for_is_told_twice() {
    let vouched = |says| Position {
        is_vouched_for: says,
        ..at(47.0, 8.0)
    };
    let mut aircraft = Aircraft::new();
    // One that says nothing of it is believed.
    for says in [Reading::no_data(), Reading::told(true)] {
        aircraft.position = Some(vouched(says));
        aircraft.go(9);
        assert_eq!(aircraft.integrity(), Integrity::Normal);
        assert_eq!(aircraft.told(), []);
    }
    aircraft.position = Some(vouched(Reading::told(false)));
    for told in [&[][..], &[], &[], &[About::NotSure], &[About::NotSure]] {
        aircraft.go(1);
        assert_eq!(aircraft.integrity(), Integrity::Lost);
        assert_eq!(aircraft.told(), told);
    }
    aircraft.position = Some(vouched(Reading::told(true)));
    for _ in 0..5 {
        aircraft.go(1);
        assert_eq!(aircraft.integrity(), Integrity::Restored);
    }
    aircraft.go(1);
    assert_eq!(aircraft.integrity(), Integrity::Normal);
    aircraft.reads_all();
    assert_eq!(aircraft.told(), []);
}

/// Without a place there is nothing that the receiver could vouch for, and that has a message of its own.
///
/// [2: ANN-187 invalid]
#[test]
fn a_receiver_without_a_place_does_not_say_twice_that_it_has_none() {
    let mut aircraft = Aircraft::new();
    aircraft.position = Some(Position {
        is_vouched_for: Reading::told(false),
        ..Position::default()
    });
    aircraft.go(4);
    let of_position = [
        About::NoSatellites,
        About::PoorCoverage,
        About::NoPositionSent,
    ];
    assert_eq!(aircraft.told(), of_position);
    assert_eq!(aircraft.integrity(), Integrity::Lost);
}

/// [2: ANN-172 failure]
#[test]
fn a_receiver_that_is_no_longer_there_has_failed() {
    let mut aircraft = Aircraft::new();
    aircraft.position = None;
    aircraft.go(4);
    let of_position = [
        About::NoSatellites,
        About::ReceiverFailed,
        About::NoPositionSent,
    ];
    assert_eq!(aircraft.told(), of_position);
}

/// An attitude unit that has failed does not say what it lacks.
///
/// [2: ANN-071 failure] [2: ANN-075 failure]
#[test]
fn without_an_attitude_nobody_asks_for_the_airspeed_or_the_satellites() {
    let mut aircraft = Aircraft::new();
    aircraft.pitch = Reading::failed(Failure::Told);
    aircraft.air.mach = Reading::no_data();
    aircraft.position = Some(Position::default());
    aircraft.go(4);
    assert_eq!(
        aircraft.told(),
        [About::PoorCoverage, About::NoPositionSent]
    );
}

/// [2: ANN-289 invalid] [2: ANN-300 invalid]
#[test]
fn a_transponder_that_is_off_sends_nothing_that_it_could_lack() {
    let both = [About::NoAltitudeSent, About::NoPositionSent];
    for (is_on, its) in [
        (Reading::told(true), &both[..]),
        (Reading::told(false), &[]),
        (Reading::no_data(), &[]),
    ] {
        let mut aircraft = Aircraft::new();
        aircraft.transponder.is_on = is_on;
        aircraft.air.pressure_altitude = Reading::no_data();
        aircraft.position = Some(Position::default());
        aircraft.go(4);
        let of_position = [About::NoSatellites, About::PoorCoverage];
        assert_eq!(aircraft.told(), [&of_position[..], its].concat());
    }
}

/// What a unit does not say any more it has not said to have failed: that is the path to it.
///
/// [2: ANN-180 failure]
#[test]
fn an_attitude_unit_that_is_silent_has_no_message_of_its_magnetometer() {
    let mut aircraft = Aircraft::new();
    aircraft.go(3);
    aircraft.falls_silent(UnitKind::Attitude, 1);
    aircraft.go(9);
    assert_eq!(aircraft.told(), [About::PathFailed]);
}

/// The magnetometer is a unit of its own, and still well. The message about it says that the position from the
/// satellites stands in, which it cannot for a whole attitude unit.
///
/// [2: ANN-180 invalid]
#[test]
fn an_attitude_unit_that_has_broken_has_no_message_of_its_magnetometer() {
    let mut aircraft = Aircraft::new();
    aircraft.is_broken = true;
    aircraft.go(9);
    assert!(!aircraft.says(About::Magnetometer));
    // Beside that the magnetometer can fail too.
    aircraft.heading.magnetometer = State::Failed(Failure::Told);
    aircraft.go(9);
    assert!(aircraft.says(About::Magnetometer));
}

/// Once the radio is silent it says that no more.
///
/// [2: ANN-126 failure] [2: ANN-128 failure]
#[test]
fn a_radio_says_itself_that_its_glideslope_receiver_has_failed() {
    let both = [(1, Which::First), (2, Which::Second)];
    for (number, which) in both {
        let mut aircraft = Aircraft::new();
        let failed = NavSignal {
            khz: is(KHZ),
            hears_slope: Reading::failed(Failure::Told),
            ..NavSignal::default()
        };
        aircraft.signals[usize::from(number == 2)] = failed;
        aircraft.go(3);
        assert_eq!(aircraft.told(), []);
        aircraft.go(1);
        assert_eq!(aircraft.told(), [About::Glideslope(which)]);
        aircraft.falls_silent(UnitKind::Nav, number);
        aircraft.go(9);
        aircraft.reads_all();
        let silent = [About::RadioSilent(which), About::PathFailed];
        assert_eq!(aircraft.told(), silent);
    }
}

/// Its course lies between two whole degrees.
///
/// [2: ANN-343 limit]
#[test]
fn a_localizer_whose_course_trembles_calls_the_crew_once() {
    let mut aircraft = Aircraft::new();
    aircraft.signals[0] = localizer("IABC", 45.49);
    aircraft.go(4);
    assert!(aircraft.calls());
    aircraft.step(&[ALERTS]);
    let read = aircraft.messages();
    let trembles = [45.51, 45.49, 45.51, 44.4, 45.51].into_iter();
    for inbound in trembles.cycle().take(20) {
        aircraft.signals[0] = localizer("IABC", inbound);
        aircraft.go(1);
        assert!(!aircraft.calls(), "{inbound}");
        assert_eq!(aircraft.messages(), read);
    }
    // Another station with the same course is another one.
    aircraft.signals[0] = localizer("IXYZ", 45.49);
    aircraft.go(1);
    assert!(aircraft.calls());
    aircraft.step(&[ALERTS]);
    // North lies between two of them too.
    let (nav, degrees) = (1, 180);
    aircraft.step(&[Act::SelectCourse { nav, degrees }]);
    for (inbound, calls) in [(359.6, true), (0.6, false), (359.0, false), (2.0, true)] {
        aircraft.signals[0] = localizer("IABC", inbound);
        aircraft.go(1);
        assert_eq!(aircraft.calls(), calls, "{inbound}");
        if calls {
            aircraft.step(&[ALERTS]);
        }
    }
}

/// Nothing of the flight before is told in a new one, and what is wrong in that is told anew.
///
/// [2: ANN-343] [2: ANN-330]
#[test]
fn a_new_flight_takes_no_message_over_from_the_one_before() {
    let mut aircraft = Aircraft::new();
    aircraft.heading.magnetometer = State::Failed(Failure::Told);
    aircraft.falls_silent(UnitKind::Com, 2);
    aircraft.go(9);
    let both = [About::Magnetometer, About::PathFailed];
    assert_eq!(aircraft.told(), both);
    aircraft.deck.new_flight();
    aircraft.heading.magnetometer = State::Valid;
    aircraft.silent = None;
    for _ in 0..10 {
        aircraft.go(1);
        assert_eq!(aircraft.told(), []);
        assert!(!aircraft.calls());
    }
    aircraft.heading.magnetometer = State::Failed(Failure::Told);
    aircraft.go(4);
    aircraft.step(&[ALERTS]);
    aircraft.deck.new_flight();
    aircraft.go(3);
    assert_eq!(aircraft.told(), []);
    aircraft.go(1);
    assert_eq!(aircraft.told(), [About::Magnetometer]);
    assert!(aircraft.calls());
}
