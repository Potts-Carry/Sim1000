// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The active plan is turned round in flight, by hand on the page of the plan.

use super::held::{approaches, course, hold};
use super::status_box::{east_leg, shown};
use super::*;
use crate::flight_plan::{Held, Variation};
use crate::navigation_status::Leg as Shown;
use avionics_base::navdata::EmptyNavDb;

/// Opens the page of the plan and takes `Invert Flight Plan` from its menu.
fn turn_round(flight: &mut Flight) {
    let acts = [
        Act::FlightPlan,
        Act::Menu,
        // Behind those that end vertical navigation and delete the plan.
        Act::LargeFms(2),
        Act::Enter,
        Act::Enter,
    ];
    let on = Display::MultiFunction;
    let hands = acts.map(|act| Hand { on, act });
    flight.now = flight.now.after(STEP);
    let (now, deck) = (flight.now, &mut flight.deck);
    flight.says.hand(flight.at, now, |readings| {
        let handed = HandedOver::new(Events::new().last(), readings);
        deck.step(now, handed, &hands, &EmptyNavDb).unwrap();
    });
}

fn order(flight: &Flight) -> Vec<&str> {
    let legs = flight.deck.navigation().plan().legs().iter();
    legs.map(|leg| leg.point().unwrap().ident.as_str())
        .collect()
}

fn between(from: &str, to: &str) -> Option<Shown> {
    let [from, to] = [from, to].map(|name| Ident::new(name).unwrap());
    Some(Shown::Between(from, to))
}

/// Between ONE and TWO on the way to the east, it leads back to the west along the same line, and then
/// to where the flight began.
///
/// [2: FPL-199] [2: FPL-220]
#[test]
fn the_way_back_begins_with_the_leg_that_is_flown() {
    let mut flight = east_leg();
    assert_eq!(shown(&mut flight).leg, between("ONE", "TWO"));
    turn_round(&mut flight);
    assert_eq!(order(&flight), ["BBBB", "TWO", "ONE", "AAAA"]);
    assert_eq!(shown(&mut flight).leg, between("TWO", "ONE"));
    let display = flight.deck.flight_display().unwrap().unit.shown();
    assert_eq!(display.course.measured().unwrap().degrees, Some(270));
    let passed = flight.fly(7.0);
    assert_eq!(names(&passed), ["AAAA"]);
}

/// The first leg of the plan is the last one of the way back.
///
/// [2: FPL-220 limit]
#[test]
fn on_the_first_leg_it_leads_straight_back() {
    let mut flight = Flight::new(&[&corner]);
    flight.at = Some(LatLon::new(0.05, 0.0));
    flight.activate(1);
    turn_round(&mut flight);
    assert_eq!(shown(&mut flight).leg, between("ONE", "AAAA"));
}

/// On the way to the first point none lies behind, and the flight goes on to it.
///
/// [2: FPL-220 limit]
#[test]
fn on_the_way_to_the_first_point_nothing_leads_back() {
    let mut flight = Flight::new(&[&|plan, numbers| {
        plan.add(fix("ONE", 1.0), numbers)?;
        plan.add(fix("TWO", 2.0), numbers)
    }]);
    flight.activate(0);
    turn_round(&mut flight);
    assert_eq!(order(&flight), ["TWO", "ONE"]);
    assert_eq!(flight.goal(), "ONE");
}

/// The destination is the origin of the way back, to which no leg leads.
///
/// [2: FPL-220 limit]
#[test]
fn on_the_last_leg_it_leads_back_too() {
    let mut flight = Flight::new(&[&corner]);
    flight.at = Some(LatLon::new(0.1, 0.15));
    flight.activate(3);
    turn_round(&mut flight);
    assert_eq!(shown(&mut flight).leg, between("BBBB", "TWO"));
}

/// The crew flies to a place of its own, which has no way back in the plan.
///
/// [2: FPL-220]
#[test]
fn a_direct_course_to_a_point_outside_the_plan_goes_on() {
    let mut flight = east_leg();
    let id = flight.deck.navigation().plan().legs()[2].id();
    let here = Here { at: flight.at };
    let plan = &mut flight.deck.counted.plan;
    plan.command_at(&PlanCommand::Remove(id), here);
    turn_round(&mut flight);
    assert_eq!(order(&flight), ["BBBB", "ONE", "AAAA"]);
    assert_eq!(flight.deck.navigation().active_place(), None);
    assert_eq!(flight.goal(), "TWO");
}

/// The crew has activated the last leg from far before it. The leg back from there is over by the time the plan is
/// turned round, and the next one is flown. It is there with the first picture.
///
/// [2: FPL-220 limit] [2: FPL-123]
#[test]
fn a_leg_back_that_lies_behind_is_not_waited_for() {
    let mut flight = east_leg();
    flight.activate(3);
    flight.step();
    assert_eq!(flight.goal(), "BBBB");
    turn_round(&mut flight);
    assert_eq!(flight.goal(), "ONE");
    let display = flight.deck.flight_display().unwrap().unit.shown();
    assert!(display.course.measured().unwrap().across_nm.is_some());
    assert_eq!(shown(&mut flight).leg, between("TWO", "ONE"));
}

/// The crew has selected a course through ONE and has flown beyond TWO since. The plan is turned round where the
/// aircraft is.
///
/// [2: FPL-220 limit] [2: PFD-161]
#[test]
fn a_selected_course_ends_when_the_plan_is_turned_round() {
    let mut flight = Flight::new(&[&corner]);
    flight.deck.set_variation(Variation(|_| Some(0.0)));
    flight.says.east_deg = Some(0.0);
    flight.activate(1);
    flight.step();
    hold(&mut flight);
    flight.at = Some(LatLon::new(0.11, 0.15));
    flight.says.track_deg = Some(90.0);
    flight.step();
    assert_eq!(course(&flight).held, Some(Held::ByCrew));
    turn_round(&mut flight);
    assert_eq!(course(&flight).held, None);
    assert_eq!(shown(&mut flight).leg, between("BBBB", "TWO"));
}

/// The plan leaves its approach out when it is turned round, and with it the point that was flown to.
///
/// [2: FPL-220 limit]
#[test]
fn a_point_that_goes_with_its_approach_is_not_flown_to_any_more() {
    let from_there = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        plan.set_origin(airport("AAAA", -0.3), numbers)?;
        approaches(plan, numbers)
    };
    let mut flight = Flight::new(&[&from_there]);
    flight.activate(2);
    flight.step();
    assert_eq!(flight.goal(), "FAF");
    turn_round(&mut flight);
    assert_eq!(order(&flight), ["BBBB", "AAAA"]);
    assert_eq!(shown(&mut flight).leg, between("BBBB", "AAAA"));
}

/// All to the north, from AAAA over a departure, ONE and TWO to BBBB and on along its approach. Behind the missed
/// approach point that climbs without a point.
fn northward(plan: &mut Plan<LEGS>, numbers: &mut Numbers) -> Result<(), PlanRefusal> {
    let to = |ident, north, role| ProcedureLeg::to(fix(ident, north), role);
    let given = Given {
        course_deg: Some(0.0),
        altitude_ft: Some(9_000.0),
        ..Given::default()
    };
    let mut climb = Leg::coded(Code::Ca, &given).unwrap();
    climb.role = FixRole::Missed;
    let approach = [
        to("FAF", 0.35, FixRole::Final),
        to("MAP", 0.45, FixRole::MissedApproachPoint),
        ProcedureLeg {
            leg: climb,
            point: None,
        },
        to("MISS", 0.6, FixRole::Missed),
    ];
    let departure = [("DEPA", 0.02), ("DEPB", 0.04)];
    let departure = departure.map(|(ident, north)| to(ident, north, FixRole::Enroute));
    plan.set_origin(airport("AAAA", 0.0), numbers)?;
    plan.set_destination(airport("BBBB", 0.3), numbers)?;
    plan.add(fix("ONE", 0.1), numbers)?;
    plan.add(fix("TWO", 0.2), numbers)?;
    plan.load(made(ProcedureKind::Departure, "AAAA"), &departure, numbers)?;
    plan.load(made(ProcedureKind::Approach, "BBBB"), &approach, numbers)
}

/// The procedures are left out, and with them the point that was flown to. The way back leads to the last point
/// of the others that lay behind the aircraft, however many legs that takes.
///
/// [2: FPL-220 limit]
#[test]
fn out_of_a_procedure_it_leads_back_from_where_the_aircraft_is() {
    for (north, place, leg) in [
        // On the departure.
        (0.01, 1, ("ONE", "AAAA")),
        (0.03, 2, ("ONE", "AAAA")),
        // The final approach fix was activated from far before it.
        (0.25, 6, ("BBBB", "TWO")),
        (0.15, 6, ("TWO", "ONE")),
        (0.05, 6, ("ONE", "AAAA")),
        // On the climb of the missed approach, and behind it.
        (0.46, 8, ("BBBB", "TWO")),
        (0.55, 9, ("BBBB", "TWO")),
    ] {
        let mut flight = Flight::new(&[&northward]);
        flight.at = Some(LatLon::new(north, 0.0));
        flight.activate(place);
        flight.step();
        assert_eq!(flight.deck.navigation().active_place(), Some(place));
        turn_round(&mut flight);
        assert_eq!(order(&flight), ["BBBB", "TWO", "ONE", "AAAA"]);
        let shown = shown(&mut flight).leg;
        assert_eq!(shown, between(leg.0, leg.1), "from {north}");
    }
}
