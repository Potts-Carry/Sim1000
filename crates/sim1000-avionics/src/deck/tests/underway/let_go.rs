// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The crew lets the plan go on far behind the waypoint that it was held at.

use super::held::{approaches, course, hold, key, rounds, rounds_behind};
use super::*;
use crate::flight_plan::{Held, Variation};

/// On its way to the first point of this plan, where magnetic north is true north, and held there.
fn held_at_one(plan: Change<'_>) -> Flight {
    let mut flight = Flight::new(&[plan]);
    flight.deck.set_variation(Variation(|_| Some(0.0)));
    flight.says.east_deg = Some(0.0);
    flight.activate(1);
    flight.step();
    hold(&mut flight);
    assert_eq!(course(&flight).held, Some(Held::ByCrew));
    flight
}

/// Two waypoints lie behind the aircraft by then. The plan goes on with the leg that it is on.
///
/// [2: PFD-161 limit] [2: ADD-289]
#[test]
fn behind_two_waypoints_the_plan_goes_on_with_the_leg_ahead() {
    let mut flight = held_at_one(&corner);
    flight.at = Some(LatLon::new(0.11, 0.15));
    flight.says.track_deg = Some(90.0);
    flight.step();
    assert_eq!(flight.goal(), "ONE");
    hold(&mut flight);
    assert_eq!((flight.goal(), course(&flight).held), ("BBBB", None));
    flight.step();
    assert_eq!(flight.goal(), "BBBB");
}

/// It does not go on over the missed approach point, however far behind that is.
///
/// [2: ADD-291] [2: PFD-161 limit]
#[test]
fn behind_the_missed_approach_point_the_plan_waits_there() {
    let mut flight = held_at_one(&approaches);
    assert_eq!(flight.goal(), "FAF");
    flight.at = Some(LatLon::new(0.35, 0.0));
    flight.step();
    hold(&mut flight);
    let held = course(&flight).held;
    assert_eq!((flight.goal(), held), ("MAP", Some(Held::ByPlan)));
    assert_eq!(key(&flight).0, "SUSP");
}

/// Fifty miles to the east of the last waypoint, so far north that the direction of the course is another one
/// there. The key turns neither the figure nor the line, however often it is pressed.
///
/// [2: PFD-161]
#[test]
fn the_key_alone_does_not_turn_the_course() {
    let there = LatLon::new(60.0, 0.0);
    let east = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        plan.set_origin(airport("AAAA", 60.0), numbers)?;
        let ident = Ident::new("ONE").unwrap();
        plan.add(NavPoint::new(ident, PointKind::Fix, there), numbers)
    };
    let mut flight = Flight::new(&[&east]);
    flight.deck.set_variation(Variation(|_| Some(0.0)));
    flight.says.east_deg = Some(0.0);
    flight.at = Some(there.moved(270.0, 10.0));
    flight.says.track_deg = Some(90.0);
    flight.activate(1);
    flight.step();
    hold(&mut flight);
    let selected = course(&flight).degrees;
    flight.at = Some(there.moved(90.0, 50.0));
    flight.step();
    let across_nm = course(&flight).across_nm.unwrap();
    for _ in 0..3 {
        hold(&mut flight);
        assert_eq!(course(&flight).held, None);
        hold(&mut flight);
        let shown = course(&flight);
        assert_eq!((shown.degrees, shown.held), (selected, Some(Held::ByCrew)));
        assert!((shown.across_nm.unwrap() - across_nm).abs() < 0.01);
    }
}

/// The leg that follows goes round the waypoint. The aircraft has not come to that yet, however far beyond the
/// waypoint it is.
///
/// [2: PFD-161 limit]
#[test]
fn a_hold_behind_the_waypoint_is_not_entered_from_afar() {
    let mut flight = rounds(Code::Hm);
    flight.deck.set_variation(Variation(|_| Some(0.0)));
    flight.says.east_deg = Some(0.0);
    flight.step();
    hold(&mut flight);
    assert_eq!(course(&flight).held, Some(Held::ByCrew));
    flight.at = Some(LatLon::new(0.19, 0.0));
    flight.step();
    hold(&mut flight);
    flight.step();
    assert_eq!((flight.goal(), course(&flight).held), ("DEPA", None));
}

/// More waypoints can lie between, all of them behind. It does not matter at which one the crew had selected
/// the course: the hold is flown to, and the course from the last waypoint is flown on.
///
/// [2: PFD-161 limit]
#[test]
fn a_leg_farther_on_begins_as_the_one_behind_the_waypoint() {
    let between = [fix("DEPX", 0.05), fix("DEPY", 0.07)];
    for (code, held) in [(Code::Hm, None), (Code::Fm, Some(Held::ByPlan))] {
        let shown = [&between[..0], &between[..1], &between].map(|before| {
            let mut flight = rounds_behind(before, code);
            flight.deck.set_variation(Variation(|_| Some(0.0)));
            flight.says.east_deg = Some(0.0);
            flight.step();
            hold(&mut flight);
            assert_eq!(course(&flight).held, Some(Held::ByCrew));
            flight.at = Some(LatLon::new(0.19, 0.0));
            flight.step();
            hold(&mut flight);
            flight.step();
            let navigation = flight.deck.navigation();
            let place = navigation.active_place().unwrap();
            assert_eq!(place, before.len() + 2, "{code:?}");
            course(&flight)
        });
        assert_eq!(shown[0].held, held);
        assert_eq!(shown, [shown[0]; 3], "{code:?}");
    }
}

/// In the turn onto the next leg the course of that is shown, and that is the one that the crew takes over. It
/// does not matter that the crew had selected one on the leg before.
///
/// [2: PFD-161]
#[test]
fn in_the_turn_the_course_that_is_shown_is_taken_over() {
    let mut flight = held_at_one(&corner);
    hold(&mut flight);
    flight.fly_to_the_turn();
    let shown = course(&flight).degrees;
    assert_eq!(shown, Some(90));
    hold(&mut flight);
    let taken = course(&flight);
    assert_eq!((taken.degrees, taken.held), (shown, Some(Held::ByCrew)));
}
