// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_plan::Direct;

use super::*;
use crate::navigation_status::{Leg as Shown, NavigationStatus};

fn ident(name: &str) -> Ident {
    Ident::new(name).unwrap()
}

/// What the box shows after another step.
pub(super) fn shown(flight: &mut Flight) -> NavigationStatus {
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
    let without = shown(&mut flight);
    assert_eq!((without.leg, without.ahead), Default::default());
    flight.activate(1);
    flight.says.east_deg = Some(-10.0);
    let first = shown(&mut flight);
    let between = |from, to| Some(Shown::Between(ident(from), ident(to)));
    assert_eq!(first.leg, between("AAAA", "ONE"));
    assert!((first.ahead.measured().unwrap().distance_nm.unwrap() - 6.0).abs() < 0.03);
    assert!((first.ahead.measured().unwrap().bearing.unwrap().0 - 10.0).abs() < 0.01);
    flight.fly(9.0);
    let second = shown(&mut flight);
    assert_eq!(second.leg, between("ONE", "TWO"));
    assert!((second.ahead.measured().unwrap().bearing.unwrap().0 - 100.0).abs() < 1.0);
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
    assert!((shown.ahead.measured().unwrap().distance_nm.unwrap() - 6.0).abs() < 0.03);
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
    let without_north = shown(&mut flight).ahead.measured().unwrap();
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

pub(super) fn east_leg() -> Flight {
    let mut flight = Flight::new(&[&corner]);
    flight.deck.set_variation(Variation(|_| Some(0.0)));
    flight.says.east_deg = Some(0.0);
    flight.says.track_deg = Some(90.0);
    flight.at = Some(LatLon::new(0.1, 0.03));
    flight.work(&[Act::FlightPlan]);
    flight.activate(2);
    flight.step();
    flight
}

fn bracket(flight: &Flight) -> Option<(Option<usize>, usize)> {
    let shown = flight.deck.flight_display().unwrap().unit.shown();
    shown
        .plan()
        .and_then(|plan| plan.active)
        .map(|active| (active.from, active.to))
}

/// Edits before the active leg leave the flown line intact; the status box and the list bracket
/// name that same flown leg (its real start, or no start if that start leg left the plan).
///
/// [2: MAP-022] [2: FPL-047]
#[test]
fn edits_before_the_active_leg_keep_the_flown_leg_name_and_bracket() {
    let between = |from, to| Some(Shown::Between(ident(from), ident(to)));
    let id = |flight: &Flight, place: usize| flight.deck.navigation().plan().legs()[place].id();
    let line_of = |flight: &Flight, want: &str| {
        let plan = flight.deck.flight_display().unwrap().unit.shown().plan()?;
        plan.lines.iter().flatten().enumerate().find_map(|(i, l)| {
            matches!(l, Line::Point(p) if p.name.ident() == Some(ident(want)))
                .then_some(plan.above + i)
        })
    };

    let mut flight = east_leg();
    let here = Here { at: flight.at };
    let expect_between = |flight: &mut Flight| {
        assert_eq!(shown(flight).leg, between("ONE", "TWO"));
        let one_line = line_of(flight, "ONE");
        assert!(one_line.is_some());
        assert_eq!(
            bracket(flight),
            Some((one_line, line_of(flight, "TWO").unwrap()))
        );
    };
    expect_between(&mut flight);

    let two = id(&flight, 2);
    let insert = PlanCommand::Insert {
        point: fix("X", 0.2),
        before: Some(two),
    };
    flight.deck.counted.plan.command_at(&insert, here);
    expect_between(&mut flight);

    let mut flight = east_leg();
    let one = id(&flight, 1);
    flight
        .deck
        .counted
        .plan
        .command_at(&PlanCommand::Remove(one), here);
    assert_eq!(shown(&mut flight).leg, between("ONE", "TWO"));
    assert_eq!(
        bracket(&flight),
        Some((None, line_of(&flight, "TWO").unwrap()))
    );
}
