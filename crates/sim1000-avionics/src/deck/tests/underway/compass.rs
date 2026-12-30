// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;
use crate::dead_reckoning::Placed;
use crate::flight_plan::{FlightPlan, Phase};
use crate::navigation_source::{Course, Leads};

/// What the compass shows once the aircraft is `at` this place, so many degrees to the north and so many
/// nautical miles to the east of AAAA.
fn shown(flight: &mut Flight, north_deg: f64, east_nm: f64) -> Course {
    flight.at = Some(LatLon::new(north_deg, 0.0).moved(90.0, east_nm));
    flight.step();
    flight
        .deck
        .flight_display()
        .unwrap()
        .unit
        .shown()
        .course
        .measured()
        .unwrap()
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
        assert!((course.deviation.unwrap().right() - deviation).abs() < 0.01);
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
        course.deviation.unwrap().right()
    };
    assert!((deviation(29.9) + 1.0).abs() < 0.01);
    let half = (deviation(30.3), deviation(30.4)).1;
    assert!((half + 1.0 / 1.5).abs() < 0.02, "{half}");
    assert!((deviation(31.5) + 0.5).abs() < 0.01);
}

/// The phase stays.
///
/// [2: PFD-116 invalid]
#[test]
fn without_a_place_there_is_neither_bar_nor_figure() {
    let mut flight = north();
    let phase = shown(&mut flight, 0.0, 0.0).phase;
    assert_eq!(phase, Some(Phase::Terminal));
    flight.at = None;
    flight.step();
    let course = flight
        .deck
        .flight_display()
        .unwrap()
        .unit
        .shown()
        .course
        .measured()
        .unwrap();
    let nothing = Course {
        degrees: None,
        phase,
        ..Course::default()
    };
    assert_eq!(course, nothing);
}

/// [2: PFD-243]
#[test]
fn without_an_active_leg_a_flight_is_enroute() {
    let mut flight = Flight::new(&[&two_points]);
    let enroute = Course {
        phase: Some(Phase::Enroute),
        ..Course::default()
    };
    for at in [flight.at, None] {
        flight.at = at;
        flight.step();
        let course = flight
            .deck
            .flight_display()
            .unwrap()
            .unit
            .shown()
            .course
            .measured()
            .unwrap();
        assert_eq!(course, enroute);
    }
}

/// The phase near an airport goes with the plan that had it, also while no position is known. It is the phase of
/// the flight until a position says otherwise.
#[test]
fn a_plan_that_is_new_begins_enroute() {
    let phase = |flight: &mut Flight| {
        flight.step();
        let shown = flight.deck.flight_display().unwrap().unit.shown();
        shown.course.measured().unwrap().phase
    };
    let by_hand = |plan: &mut FlightPlan| {
        let nowhere = Here::default();
        plan.carry_out(&PlanCommand::Clear, nowhere).unwrap();
    };
    let without_power = |plan: &mut FlightPlan| plan.clear();
    for clear in [by_hand, without_power] {
        let mut flight = north();
        assert_eq!(shown(&mut flight, 0.0, 0.0).phase, Some(Phase::Terminal));
        flight.at = None;
        flight.step();
        let plan = &mut flight.deck.counted.plan;
        clear(plan);
        plan.change(&two_points).unwrap();
        flight.activate(1);
        assert_eq!(phase(&mut flight), Some(Phase::Enroute));
    }
    let mut never_known = Flight::new(&[&two_points]);
    never_known.at = None;
    never_known.activate(1);
    assert_eq!(phase(&mut never_known), Some(Phase::Enroute));
    never_known.at = Some(LatLon::new(0.0, 0.0));
    assert_eq!(phase(&mut never_known), Some(Phase::Terminal));
}

/// The scale widens and narrows with the way that is flown along a plan. A new plan begins with that of its
/// phase, however near the aircraft still is.
#[test]
fn a_plan_that_is_new_has_a_scale_of_its_own() {
    let from_there = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        plan.set_origin(airport("CCCC", 0.5), numbers)?;
        plan.set_destination(airport("BBBB", 4.0), numbers)?;
        plan.add(fix("TWO", 2.0), numbers)
    };
    let mut flight = north();
    for north_nm in [30.5, 31.8] {
        shown(&mut flight, north_nm / 60.0, 1.0);
    }
    let wide = shown(&mut flight, 31.9 / 60.0, 1.0)
        .deviation
        .unwrap()
        .right();
    assert!((wide + 0.5).abs() < 0.01, "{wide}");
    flight.at = None;
    flight.step();
    flight.deck.counted.plan.clear();
    flight.deck.counted.plan.change(&from_there).unwrap();
    flight.activate(1);
    let there = shown(&mut flight, 32.0 / 60.0, 1.0);
    assert_eq!(there.phase, Some(Phase::Terminal));
    let narrow = there.deviation.unwrap().right();
    assert!((narrow + 1.0).abs() < 0.01, "{narrow}");
}

/// The phase needs a place and no direction. It stays when the place is lost after that.
#[test]
fn the_phase_of_an_aircraft_that_tells_no_direction_stays_too() {
    let mut flight = Flight::new(&[&two_points]);
    flight.says.track_deg = None;
    flight.at = None;
    flight.activate(1);
    let phases = [None, Some(LatLon::new(0.0, 0.0)), None].map(|at| {
        flight.at = at;
        flight.step();
        flight
            .deck
            .flight_display()
            .unwrap()
            .unit
            .shown()
            .course
            .measured()
            .unwrap()
            .phase
    });
    assert_eq!(
        phases,
        [
            Some(Phase::Enroute),
            Some(Phase::Terminal),
            Some(Phase::Terminal)
        ]
    );
}

/// Behind the waypoint from which it is flown.
#[test]
fn a_leg_that_leads_away_is_from_its_waypoint() {
    let mut flight = departs(Code::Fm);
    flight.fly(8.0);
    flight.step();
    let course = flight
        .deck
        .flight_display()
        .unwrap()
        .unit
        .shown()
        .course
        .measured()
        .unwrap();
    assert_eq!(course.leads, Some(Leads::From));
}

/// Presses the softkey with `label` on the flight display through `Deck::step`.
fn press_label(flight: &mut Flight, label: &str) {
    let keys = flight.deck.flight_display().unwrap().unit.shown().softkeys;
    let slot = keys
        .iter()
        .zip(1..)
        .find_map(|(key, slot)| (key.as_ref()?.label == label).then_some(slot))
        .unwrap();
    flight.work(&[Act::Softkey(slot)]);
}

/// Selects GPS for Bearing Pointer 1 via the PFD Opt softkey menu.
pub(super) fn select_gps_bearing_one(flight: &mut Flight) {
    press_label(flight, "PFD Opt");
    for _ in 0..3 {
        press_label(flight, "Bearing 1");
    }
}

/// [2: PFD-110, PFD-111]
#[test]
fn gps_bearing_window_tracks_active_waypoint() {
    use crate::bearings::{Name, Pointer};
    use crate::navigation_source::Source;
    use crate::navigation_status::Ahead;

    let mut flight = north();
    select_gps_bearing_one(&mut flight);
    let shown = flight.deck.flight_display().unwrap().unit.shown();
    let one = Some(Name::Letters(Ident::new("ONE").unwrap()));
    let Ahead {
        bearing,
        distance_nm,
    } = shown.navigation.ahead.measured().unwrap();
    assert_eq!(
        shown.stations.pointers[0],
        Some(Pointer {
            source: Source::Satellites,
            name: one,
            to: bearing.map(|bearing| Placed::Measured(bearing.0)),
            distance_nm: distance_nm.map(Placed::Measured),
        })
    );
    assert!(shown.stations.pointers[0].unwrap().to.is_some());
    assert!(distance_nm.is_some());

    // Without position or magnetic variation, the waypoint name remains and bearing drops out. The distance
    // needs the position alone.
    for (at, east) in [(None, Some(-10.0)), (Some(LatLon::new(0.1, 0.0)), None)] {
        flight.at = at;
        flight.says.east_deg = east;
        flight.step();
        let shown = flight
            .deck
            .flight_display()
            .unwrap()
            .unit
            .shown()
            .stations
            .pointers[0]
            .unwrap();
        assert_eq!((shown.name, shown.to), (one, None));
        assert_eq!(shown.distance_nm.is_some(), at.is_some());
    }
}

/// [2: PFD-111]
#[test]
fn gps_bearing_window_blanks_without_active_waypoint() {
    use crate::bearings::Pointer;
    use crate::navigation_source::Source;

    let blank = Some(Pointer {
        source: Source::Satellites,
        name: None,
        to: None,
        distance_nm: None,
    });

    let mut idle = Flight::new(&[&two_points]);
    idle.says.east_deg = Some(-10.0);
    idle.step();
    select_gps_bearing_one(&mut idle);
    assert_eq!(
        idle.deck
            .flight_display()
            .unwrap()
            .unit
            .shown()
            .stations
            .pointers[0],
        blank
    );

    let mut altitude_leg = departs(Code::Fm);
    altitude_leg.says.east_deg = Some(-10.0);
    altitude_leg.activate(2);
    altitude_leg.step();
    assert!(
        altitude_leg
            .deck
            .navigation()
            .active()
            .unwrap()
            .leg()
            .ends_at()
            .is_none()
    );
    select_gps_bearing_one(&mut altitude_leg);
    assert_eq!(
        altitude_leg
            .deck
            .flight_display()
            .unwrap()
            .unit
            .shown()
            .stations
            .pointers[0],
        blank
    );
}
