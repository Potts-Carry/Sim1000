// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The crew flies direct to the place at which the pointer points.

use super::super::marks::{airport_and_plan, settle, step_on};
use super::*;
use crate::direct_to::DirectWindow;
use crate::user_points::{Comment, Reference, UserPoint};

/// The window for the direct course on this display.
fn window(flight: &Flight, on: Display) -> Option<DirectWindow> {
    match flight.deck.screen(on).unwrap() {
        Screen::Flight(running) => running.unit.shown().direct().copied(),
        Screen::Pages(running) => running.unit.shown().direct().copied(),
        Screen::Start(_) => None,
    }
}

fn ident(flight: &Flight, on: Display) -> Option<String> {
    let found = window(flight, on)?.found?;
    Some(found.waypoint.ident.as_str().to_owned())
}

/// The window opens with the waypoint under the pointer, which is flown as any other one. The plan of the crew matters
/// less than what it points at.
///
/// [2: FPL-251]
#[test]
fn the_key_takes_the_waypoint_under_the_pointer() {
    for (on, ring) in RINGS {
        let (mut flight, region) = airport_and_plan();
        let work = |flight: &mut Flight, acts: &[Act]| step_on(flight, &region, on, acts);
        work(&mut flight, &[]);
        flight.work_on(Display::Flight, &TO_INSET);
        settle(&mut flight, &region, &[]);
        work(&mut flight, &[Act::PushStick]);
        // The intersection is seven miles to the north.
        let ups = (7.0 / 25.0 * ring / 3.0).round() as usize;
        work(&mut flight, &taps(UP, ups));
        assert_eq!(
            pointed(&flight, on).unwrap().under.unwrap().name.as_str(),
            "INT"
        );
        work(&mut flight, &[Act::DirectTo]);
        assert_eq!(ident(&flight, on).as_deref(), Some("INT"));
        work(&mut flight, &[Act::Enter]);
        work(&mut flight, &[Act::Enter]);
        assert_eq!((window(&flight, on), flight.goal()), (None, "INT"));
        assert!(
            flight
                .deck
                .user_points()
                .get(Ident::new("MAPWPT").unwrap())
                .is_none()
        );
    }
}

/// Without a waypoint there the window has one that is made of the place when the aircraft flies to it. It is
/// temporary, and the next one takes its place.
///
/// [2: FPL-038] [2: FPL-251]
#[test]
fn a_place_without_a_waypoint_becomes_one() {
    let name = Ident::new("MAPWPT").unwrap();
    for (on, _) in RINGS {
        let mut flight = with_both(&[&two_points]);
        let made = |flight: &Flight| flight.deck.user_points().get(name).copied();
        for side in [RIGHT, UP] {
            let before = made(&flight);
            flight.work_on(on, &[Act::PushStick]);
            flight.work_on(on, &taps(side, 10));
            let there = pointed(&flight, on).unwrap().at;
            flight.work_on(on, &[Act::DirectTo]);
            assert_eq!(ident(&flight, on).as_deref(), Some("MAPWPT"));
            flight.work_on(on, &[Act::Enter]);
            // The crew can still leave it at that.
            assert_eq!(made(&flight), before);
            flight.work_on(on, &[Act::Enter]);
            assert_eq!((window(&flight, on), flight.goal()), (None, "MAPWPT"));
            let its = made(&flight).unwrap();
            assert_eq!((its.at, its.is_temporary), (there, true));
            flight.work_on(on, &[Act::PushStick]);
        }
        assert_eq!(flight.deck.user_points().all().len(), 1);
    }
}

/// One of that name which the crew keeps stays where it is. The aircraft flies to the place of the pointer all the same.
///
/// [2: FPL-251 limit]
#[test]
fn a_waypoint_of_that_name_that_the_crew_keeps_stays() {
    let on = Display::MultiFunction;
    let mut flight = Flight::new(&[]);
    flight.step();
    let own = UserPoint {
        ident: Ident::new("MAPWPT").unwrap(),
        at: LatLon::new(50.0, 0.0),
        reference: Reference::Place,
        comment: Comment::EMPTY,
        is_temporary: false,
    };
    assert!(flight.deck.counted.points.add(own));
    flight.work_on(on, &[Act::PushStick]);
    flight.work_on(on, &taps(UP, 10));
    let there = pointed(&flight, on).unwrap().at;
    flight.work_on(on, &[Act::DirectTo]);
    flight.work_on(on, &[Act::Enter]);
    flight.work_on(on, &[Act::Enter]);
    let flown = flight.deck.navigation().active().unwrap().leg().ends_at();
    assert_eq!(flown.unwrap().at, there);
    assert_eq!(flight.deck.user_points().get(own.ident), Some(&own));
}

/// While the place of the aircraft is not known the window opens and says that it cannot be flown.
///
/// [2: FPL-038 invalid]
#[test]
fn it_is_not_flown_from_nowhere() {
    use crate::direct_to::Over;
    use crate::plan_work::PlanFault;
    let on = Display::MultiFunction;
    let mut flight = Flight::new(&[]);
    flight.step();
    flight.work_on(on, &[Act::PushStick]);
    flight.work_on(on, &taps(UP, 10));
    (flight.at, flight.says.ground_kt) = (None, None);
    (0..10).for_each(|_| flight.step());
    flight.work_on(on, &[Act::DirectTo]);
    flight.work_on(on, &[Act::Enter]);
    flight.work_on(on, &[Act::Enter]);
    let fault = Some(Over::Fault(PlanFault::NoPosition));
    assert_eq!(window(&flight, on).unwrap().over, fault);
    assert_eq!(flight.deck.user_points().all().len(), 0);
}
