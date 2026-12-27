// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;
use crate::flight_plan::Phase;
use crate::navigation_source::{Course, Leads};

/// What the compass shows once the aircraft is `at` this place, so many degrees to the north and so many
/// nautical miles to the east of AAAA.
fn shown(flight: &mut Flight, north_deg: f64, east_nm: f64) -> Course {
    flight.at = Some(LatLon::new(north_deg, 0.0).moved(90.0, east_nm));
    flight.step();
    flight.deck.flight_display().unwrap().unit.shown().course
}

/// North along a leg of 60 miles from AAAA, 240 miles before BBBB.
fn north() -> Flight {
    let mut flight = Flight::new(&[&two_points]);
    flight.activate(1);
    flight.says.east_deg = Some(-10.0);
    flight.step();
    flight
}

/// Half a scale to the right of the leg the bar stands half a scale to the left.
///
/// [2: PFD-116, PFD-143, PFD-144]
#[test]
fn the_bar_shows_where_the_active_leg_is() {
    let mut flight = north();
    for (north_deg, east_nm, phase, deviation) in [
        (0.1, 0.5, Phase::Terminal, -0.5),
        (0.1, -1.5, Phase::Terminal, 1.5),
        (0.7, 1.0, Phase::Enroute, -0.5),
        (0.7, -5.0, Phase::Enroute, 2.5),
    ] {
        // From one of these places to the next the scale has gone over.
        let course = shown(&mut flight, north_deg, east_nm);
        assert_eq!((course.phase, course.degrees), (Some(phase), Some(10)));
        assert_eq!(course.leads, Some(Leads::To));
        assert!((course.across_nm.unwrap() - east_nm).abs() < 0.01);
        assert!((course.deviation.unwrap() - deviation).abs() < 0.01);
    }
}

/// [2: PFD-134 limit] [2: PFD-137 limit]
#[test]
fn a_flight_is_enroute_from_thirty_miles_on_until_thirty_one_before_the_end() {
    let mut flight = north();
    let mut phase = |north_nm: f64| shown(&mut flight, north_nm / 60.0, 0.0).phase;
    assert_eq!(phase(29.9), Some(Phase::Terminal));
    assert_eq!(phase(30.2), Some(Phase::Enroute));
    assert_eq!(phase(240.0 - 31.2), Some(Phase::Enroute));
    assert_eq!(phase(240.0 - 30.8), Some(Phase::Terminal));
}

/// Both displays go by the one scale of the deck, which widens with each step along the way.
///
/// [2: PFD-134]
#[test]
fn the_scale_widens_while_a_mile_is_flown() {
    let mut flight = north();
    let mut deviation = |north_nm: f64| {
        let course = shown(&mut flight, north_nm / 60.0, 1.0);
        course.deviation.unwrap()
    };
    assert!((deviation(29.9) + 1.0).abs() < 0.01);
    let half = (deviation(30.3), deviation(30.4)).1;
    assert!((half + 1.0 / 1.5).abs() < 0.02, "{half}");
    assert!((deviation(31.5) + 0.5).abs() < 0.01);
}

/// [2: PFD-116 invalid]
#[test]
fn without_a_place_there_is_neither_bar_nor_figure() {
    let mut flight = north();
    flight.at = None;
    flight.step();
    let course = flight.deck.flight_display().unwrap().unit.shown().course;
    let nothing = Course {
        degrees: None,
        ..Course::default()
    };
    assert_eq!(course, nothing);
}

/// Behind the waypoint from which it is flown.
#[test]
fn a_leg_that_leads_away_is_from_its_waypoint() {
    let mut flight = departs(Code::Fm);
    flight.fly(8.0);
    flight.step();
    let course = flight.deck.flight_display().unwrap().unit.shown().course;
    assert_eq!(course.leads, Some(Leads::From));
}
