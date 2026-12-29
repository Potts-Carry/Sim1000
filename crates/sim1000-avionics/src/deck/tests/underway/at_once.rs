// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What a command changes is there with the picture of the same step.

use super::held::{course, hold};
use super::*;
use crate::flight_plan::Phase;

/// Between TWO and BBBB, on the way to the north, with the plan open on this display. No leg is active.
fn opened_on(on: Display) -> Flight {
    let mut flight = Flight::new(&[&corner]);
    flight.deck.set_variation(Variation(|_| Some(0.0)));
    flight.says.east_deg = Some(0.0);
    flight.at = Some(LatLon::new(0.09, 0.15));
    flight.work_on(on, &[Act::FlightPlan]);
    assert_eq!(flight.deck.navigation().active(), None);
    flight
}

#[test]
fn a_leg_that_is_activated_has_its_course_and_its_bar() {
    for (on, cursor) in [
        (Display::Flight, &[][..]),
        (Display::MultiFunction, &[Act::PushFms][..]),
    ] {
        let mut flight = opened_on(on);
        flight.work_on(on, cursor);
        let to_one = [Act::LargeFms(1), Act::Menu, Act::Enter, Act::Enter];
        flight.work_on(on, &to_one);
        assert_eq!(flight.goal(), "ONE", "{on:?}");
        let there = course(&flight);
        assert_eq!(there.degrees, Some(360), "{on:?}");
        assert!(there.deviation.is_some(), "{on:?}");
        // The phase that the flight has here stays when the position is lost with the next step.
        let phase = there.phase;
        assert_eq!(phase, Some(Phase::Terminal));
        flight.at = None;
        flight.step();
        assert_eq!(course(&flight).phase, phase, "{on:?}");
    }
}

/// Activating a leg at a known position without a track or heading keeps that phase when position is lost.
#[test]
fn a_leg_activated_without_direction_keeps_phase_when_position_is_lost() {
    let mut flight = Flight::new(&[&two_points]);
    flight.says.track_deg = None;
    flight.at = Some(LatLon::new(0.0, 0.0));
    flight.work(&[
        Act::FlightPlan,
        Act::LargeFms(1),
        Act::Menu,
        Act::Enter,
        Act::Enter,
    ]);
    assert_eq!(flight.goal(), "ONE");
    assert_eq!(course(&flight).phase, Some(Phase::Terminal));
    flight.at = None;
    flight.step();
    assert_eq!(course(&flight).phase, Some(Phase::Terminal));
}

/// Both displays ask about the same leg, and both are answered.
#[test]
fn a_leg_that_is_activated_twice_keeps_its_course_and_its_bar() {
    let mut flight = opened_on(Display::Flight);
    flight.work_on(
        Display::MultiFunction,
        &[Act::FlightPlan, Act::PushFms, Act::LargeFms(1), Act::Menu],
    );
    flight.work_on(Display::Flight, &[Act::LargeFms(1), Act::Menu]);
    for on in [Display::Flight, Display::MultiFunction] {
        flight.work_on(on, &[Act::Enter]);
    }
    for on in [Display::Flight, Display::MultiFunction] {
        flight.work_on(on, &[Act::Enter]);
        assert_eq!(flight.goal(), "ONE", "{on:?}");
        let there = course(&flight);
        assert_eq!(there.degrees, Some(360), "{on:?}");
        assert_eq!(there.phase, Some(Phase::Terminal), "{on:?}");
        assert!(there.deviation.is_some(), "{on:?}");
    }
}

/// [2: FPL-199]
#[test]
fn a_plan_that_is_turned_round_has_its_course_and_its_bar() {
    // How many lines of the menu stand before the one that turns it round. The page has one more.
    for (on, before) in [(Display::Flight, 2), (Display::MultiFunction, 3)] {
        let mut flight = opened_on(on);
        let turned = [Act::Menu, Act::LargeFms(before), Act::Enter, Act::Enter];
        flight.work_on(on, &turned);
        assert_eq!(flight.goal(), "TWO", "{on:?}");
        let course = course(&flight);
        assert_eq!(course.degrees, Some(270), "{on:?}");
        assert_eq!(course.phase, Some(Phase::Terminal), "{on:?}");
        assert!(course.deviation.is_some(), "{on:?}");
    }
}

/// Near the destination the scale changes with the way that is flown. When the course of the crew ends, the plan
/// goes on as if the aircraft had been at the waypoint, and no such way was flown.
#[test]
fn the_scale_stays_when_a_selected_course_ends() {
    let from_the_end = |nm: f64| LatLon::new(0.0, 1.5 - nm / 60.0);
    let to_the_east = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        let point = |ident, kind, at| NavPoint::new(Ident::new(ident).unwrap(), kind, at);
        let end = |ident, nm| PlanEnd::at(point(ident, PointKind::Airport, from_the_end(nm)));
        plan.set_origin(Some(end("AAAA", 90.0)), numbers)?;
        plan.set_destination(Some(end("BBBB", 0.0)), numbers)?;
        plan.add(point("ONE", PointKind::Fix, from_the_end(30.8)), numbers)
    };
    let mut flight = Flight::new(&[&to_the_east]);
    flight.deck.set_variation(Variation(|_| Some(0.0)));
    flight.says.east_deg = Some(0.0);
    flight.says.track_deg = Some(90.0);
    flight.at = Some(from_the_end(31.1));
    flight.activate(1);
    flight.step();
    flight.at = Some(from_the_end(30.9));
    flight.step();
    hold(&mut flight);
    flight.at = Some(LatLon::new(0.005, 1.5 - 30.6 / 60.0));
    flight.step();
    let full_nm = |flight: &Flight| {
        let course = course(flight);
        (course.across_nm.unwrap() / course.deviation.unwrap().right()).abs()
    };
    let before = full_nm(&flight);
    assert!(before > 1.2 && before < 1.8, "{before}");
    hold(&mut flight);
    assert_eq!(course(&flight).held, None);
    assert_eq!(flight.deck.navigation().active_place(), Some(2));
    assert_eq!(flight.goal(), "BBBB");
    let after = full_nm(&flight);
    assert!((after - before).abs() < 1e-9, "{before} {after}");
}
