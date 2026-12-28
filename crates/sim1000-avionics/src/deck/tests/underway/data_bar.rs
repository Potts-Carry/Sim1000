// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The data bar of the multi-function display while a plan is flown.

use core::time::Duration;

use super::status_box::east_leg;
use super::*;
use crate::multi_function_display::Datum;

/// The desired track and the seconds to the waypoint.
fn told(flight: &Flight) -> (Option<u16>, Option<u64>) {
    let unit = flight.deck.multi_function_display().unwrap().unit;
    let [_, desired, _, time] = unit.shown().data.measured().unwrap();
    let (Datum::DesiredTrack(desired), Datum::TimeEnroute(time)) = (desired, time) else {
        panic!("{desired:?} {time:?}");
    };
    (desired, time.as_ref().map(Duration::as_secs))
}

/// Seven hundredths of a degree before TWO, which are 4.2 miles, at two miles a minute.
///
/// [2: MAP-040, MAP-045, MAP-050]
#[test]
fn the_bar_shows_the_course_and_the_time_of_the_active_leg() {
    let mut flight = east_leg();
    let (desired, time) = told(&flight);
    assert_eq!(desired, Some(90));
    assert!(time.unwrap().abs_diff(126) < 2, "{time:?}");
    // It is the course of the leg and not the way to its end.
    flight.at = Some(LatLon::new(0.11, 0.03));
    flight.step();
    assert_eq!(told(&flight).0, Some(90));
    // Twice as fast it takes half the time.
    flight.says.ground_kt = Some(240.0);
    flight.step();
    let (_, half) = told(&flight);
    assert!(half.unwrap().abs_diff(63) < 2, "{half:?}");
}

/// [2: MAP-045 invalid] [2: MAP-050 invalid]
#[test]
fn what_is_not_known_of_the_leg_is_not_shown() {
    let mut flight = east_leg();
    // It stands, or creeps.
    for knots in [0.0, 0.001] {
        flight.says.ground_kt = Some(knots);
        flight.step();
        assert_eq!(told(&flight), (Some(90), None), "{knots}");
    }
    flight.says.ground_kt = None;
    flight.step();
    assert_eq!(told(&flight), (Some(90), None));
    flight.says.ground_kt = Some(120.0);
    flight.at = None;
    flight.step();
    assert_eq!(told(&flight), (None, None));
    // Without a plan there is no leg.
    let mut flight = Flight::new(&[]);
    flight.step();
    assert_eq!(told(&flight), (None, None));
}
