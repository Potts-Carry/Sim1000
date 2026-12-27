// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_plan::Direct;

use super::*;
use crate::navigation_status::{Leg as Shown, NavigationStatus};

fn ident(name: &str) -> Ident {
    Ident::new(name).unwrap()
}

/// What the box shows after another step.
fn shown(flight: &mut Flight) -> NavigationStatus {
    flight.step();
    flight
        .deck
        .flight_display()
        .unwrap()
        .unit
        .shown()
        .navigation
}

/// Along the plan, ten degrees to the west of whose true north the compass has its own.
///
/// [2: MAP-022] [2: MAP-024]
#[test]
fn the_box_has_the_active_leg_and_the_way_to_its_end() {
    let mut flight = Flight::new(&[&corner]);
    assert_eq!(shown(&mut flight), NavigationStatus::default());
    flight.activate(1);
    flight.says.east_deg = Some(-10.0);
    let first = shown(&mut flight);
    let between = |from, to| Some(Shown::Between(ident(from), ident(to)));
    assert_eq!(first.leg, between("AAAA", "ONE"));
    assert!((first.ahead.distance_nm.unwrap() - 6.0).abs() < 0.03);
    assert!((first.ahead.bearing.unwrap().0 - 10.0).abs() < 0.01);
    flight.fly(9.0);
    let second = shown(&mut flight);
    assert_eq!(second.leg, between("ONE", "TWO"));
    assert!((second.ahead.bearing.unwrap().0 - 100.0).abs() < 1.0);
}

/// [2: MAP-022]
#[test]
fn a_waypoint_that_is_flown_direct_to_stands_alone() {
    let mut flight = Flight::new(&[&corner]);
    flight.activate(1);
    // The one that is flown to is taken out of the plan, and stays the goal.
    let plan = &mut flight.deck.counted.plan;
    let id = plan.navigation().plan().legs()[1].id();
    plan.command_at(&PlanCommand::Remove(id), Here { at: flight.at });
    let shown = shown(&mut flight);
    assert_eq!(shown.leg, Some(Shown::Direct(ident("ONE"))));
    assert!((shown.ahead.distance_nm.unwrap() - 6.0).abs() < 0.03);
}

/// Also with a leg of the plan before it, which is not flown then, and on a course that the crew has chosen.
///
/// [2: MAP-022]
#[test]
fn a_waypoint_in_the_plan_that_is_flown_direct_to_stands_alone() {
    for course_deg in [None, Some(45.0)] {
        let mut flight = Flight::new(&[&corner]);
        flight.activate(1);
        let plan = &mut flight.deck.counted.plan;
        let direct = Direct {
            course_deg,
            ..Direct::default()
        };
        let leg = plan.navigation().plan().legs()[2].id();
        plan.command_at(
            &PlanCommand::DirectTo { leg, direct },
            Here { at: flight.at },
        );
        let shown = shown(&mut flight);
        assert_eq!(
            shown.leg,
            Some(Shown::Direct(ident("TWO"))),
            "{course_deg:?}"
        );
    }
}

/// [2: PFD-238]
#[test]
fn what_is_not_known_is_not_in_the_box() {
    let mut flight = Flight::new(&[&corner]);
    flight.activate(1);
    let without_north = shown(&mut flight).ahead;
    assert!(without_north.distance_nm.is_some() && without_north.bearing.is_none());
    flight.says.east_deg = Some(0.0);
    flight.at = None;
    let nowhere = shown(&mut flight);
    assert!(nowhere.leg.is_some());
    assert_eq!(nowhere.ahead, NavigationStatus::default().ahead);
}

/// One that ends at an altitude and not at a waypoint, and has no symbol yet.
#[test]
fn a_leg_to_no_waypoint_is_not_told_as_another_one() {
    let mut flight = departs(Code::Fa);
    flight.says.altitude_ft = Some(1_000.0);
    assert!(shown(&mut flight).leg.is_some());
    flight.fly(8.0);
    assert_eq!(flight.deck.navigation().active_place(), Some(2));
    assert_eq!(shown(&mut flight).leg, None);
}
