// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The active plan is turned round in flight, by hand on the page of the plan.

use super::status_box::{east_leg, shown};
use super::*;
use crate::navigation_status::Leg as Shown;

/// Opens the page of the plan and takes `Invert Flight Plan` from its menu.
fn turn_round(flight: &mut Flight) {
    let acts = [
        Act::FlightPlan,
        Act::Menu,
        Act::LargeFms(1),
        Act::Enter,
        Act::Enter,
    ];
    let on = Display::MultiFunction;
    let hands = acts.map(|act| Hand { on, act });
    flight.now = flight.now.after(STEP);
    let (now, deck) = (flight.now, &mut flight.deck);
    flight.says.hand(flight.at, now, |readings| {
        let handed = HandedOver::new(Events::new().last(), readings);
        deck.step(now, handed, &hands).unwrap();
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
    assert_eq!(display.course.degrees, Some(270));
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
