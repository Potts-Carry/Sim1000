// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::legs::Side;

use super::*;
use crate::flight_plan::{Change as Changes, Cue};
use crate::navigation_status::NavigationStatus;

fn shown(flight: &Flight) -> NavigationStatus {
    let unit = flight.deck.flight_display().unwrap().unit;
    unit.shown().navigation
}

/// Everything that is said along so many miles, each once, with the waypoint that is flown to meanwhile.
fn said(flight: &mut Flight, nm: f64) -> Vec<(Cue, String)> {
    let mut said: Vec<(Cue, String)> = Vec::new();
    for _ in 0..(nm / STEP_NM) as u32 {
        flight.fly(STEP_NM / 2.0);
        if let Some(cue) = shown(flight).cue
            && said.last().is_none_or(|(last, _)| *last != cue)
        {
            said.push((cue, flight.goal().to_owned()));
        }
    }
    said
}

/// On the first leg of this plan, where magnetic north lies ten degrees to the west of true north.
fn on_the_first_leg(plan: Change<'_>) -> Flight {
    let mut flight = Flight::new(&[plan]);
    flight.says.east_deg = Some(-10.0);
    flight.activate(1);
    flight
}

/// It is counted down from ten, and stays until the next leg is the active one.
///
/// [2: ADD-297] [2: MAP-023]
#[test]
fn a_turn_is_announced_for_ten_seconds_and_told_while_it_begins() {
    let mut flight = on_the_first_leg(&corner);
    // The turn begins 0.78 miles before ONE.
    assert_eq!(said(&mut flight, 4.8), []);
    let told = said(&mut flight, 2.0);
    let cue = |seconds| Cue {
        change: Changes::Turn(Side::Right),
        degrees: 100,
        seconds,
    };
    let mut wanted: Vec<_> = (1..=10).rev().map(|count| cue(Some(count))).collect();
    wanted.push(cue(None));
    let cues: Vec<_> = told.iter().map(|(cue, _)| *cue).collect();
    assert_eq!(cues, wanted);
    assert!(told.iter().all(|(_, goal)| goal == "ONE"));
    assert_eq!((flight.goal(), shown(&flight).cue), ("TWO", None));
}

/// At 120 knots it is a third of a mile, and at 60 a sixth.
///
/// [2: ADD-297]
#[test]
fn ten_seconds_are_a_shorter_way_for_a_slower_aircraft() {
    let way = |kt: f64| {
        let mut flight = on_the_first_leg(&corner);
        flight.says.ground_kt = Some(kt);
        fly_until(&mut flight, is_counted);
        fly_until(&mut flight, |cue| !is_counted(cue))
    };
    assert!((way(120.0) - 1.0 / 3.0).abs() < 0.05);
    assert!((way(60.0) - 1.0 / 6.0).abs() < 0.05);
}

/// Flies on until something is said that is `ready`. How far, nautical miles.
fn fly_until(flight: &mut Flight, ready: impl Fn(Option<Cue>) -> bool) -> f64 {
    for step in 0..500 {
        flight.fly(STEP_NM / 2.0);
        if ready(shown(flight).cue) {
            return f64::from(step) * STEP_NM;
        }
    }
    panic!("{:?}", shown(flight));
}

fn is_counted(cue: Option<Cue>) -> bool {
    cue.is_some_and(|cue| cue.seconds.is_some())
}

/// It is counted in the light and in the dark, and is always light while it is flown.
///
/// [2: ADD-296] [2: ADD-297]
#[test]
fn it_flashes_while_it_is_counted_down() {
    let mut flight = on_the_first_leg(&corner);
    fly_until(&mut flight, is_counted);
    let mut stand = |ready: fn(&NavigationStatus) -> bool| {
        for _ in 0..100 {
            flight.step();
            if ready(&shown(&flight)) {
                return true;
            }
        }
        false
    };
    assert!(stand(|status| status.is_dark && status.cue.is_some()));
    assert!(stand(|status| !status.is_dark));
    fly_until(&mut flight, |cue| !is_counted(cue));
    for _ in 0..100 {
        flight.step();
        let shown = shown(&flight);
        assert_eq!(shown.cue.map(|cue| cue.seconds), Some(None));
        assert!(!shown.is_dark);
    }
}

/// North to ONE, and from there to TWO, five degrees farther to the west.
fn bend(plan: &mut Plan<LEGS>, numbers: &mut Numbers) -> Result<(), PlanRefusal> {
    let one = fix("ONE", 0.1);
    let two = NavPoint::new(
        Ident::new("TWO").unwrap(),
        PointKind::Fix,
        one.at.moved(355.0, 6.0),
    );
    plan.set_origin(airport("AAAA", 0.0), numbers)?;
    plan.add(one, numbers)?;
    plan.add(two, numbers)
}

/// [2: ADD-296]
#[test]
fn a_small_change_is_the_next_course() {
    let mut flight = on_the_first_leg(&bend);
    let told = said(&mut flight, 7.0);
    let (first, _) = told.first().unwrap();
    let wanted = Cue {
        change: Changes::Track,
        degrees: 5,
        seconds: Some(10),
    };
    assert_eq!(*first, wanted);
    assert!(told.iter().all(|(cue, _)| cue.degrees == 5));
}

/// North to DEPA, which is flown over, and then on this magnetic heading.
fn onto_a_heading(magnetic_deg: f64) -> Flight {
    let there = fix("DEPA", 0.1);
    let given = Given {
        course_deg: Some(magnetic_deg - 10.0),
        ..Given::default()
    };
    let heading = ProcedureLeg {
        leg: Leg::coded(Code::Vm, &given).unwrap(),
        point: None,
    };
    let mut over = ProcedureLeg::to(there, FixRole::Enroute);
    over.leg.overfly = true;
    let legs = [over, heading];
    let departure = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        two_points(plan, numbers)?;
        plan.load(made(ProcedureKind::Departure, "AAAA"), &legs, numbers)
    };
    on_the_first_leg(&departure)
}

/// [2: ADD-296] [2: ADD-297]
#[test]
fn a_leg_on_a_heading_has_the_heading() {
    for (degrees, change) in [
        (15, Changes::Heading),
        (90, Changes::Turn(Side::Right)),
        (280, Changes::Turn(Side::Left)),
    ] {
        let mut flight = onto_a_heading(f64::from(degrees));
        fly_until(&mut flight, is_counted);
        let wanted = Cue {
            change,
            degrees,
            seconds: Some(10),
        };
        assert_eq!(shown(&flight).cue, Some(wanted));
    }
}

/// [2: ADD-297 invalid]
#[test]
fn nothing_is_said_of_a_turn_that_is_not_known_or_does_not_come() {
    let near = || {
        let mut flight = on_the_first_leg(&corner);
        fly_until(&mut flight, is_counted);
        flight
    };
    let none = |mut flight: Flight| {
        flight.step();
        assert_eq!(shown(&flight).cue, None);
    };
    let mut flight = near();
    flight.at = None;
    none(flight);
    let mut flight = near();
    flight.says.ground_kt = None;
    none(flight);
    let mut flight = near();
    flight.says.east_deg = None;
    none(flight);
    // The crew has stopped the plan at ONE.
    let mut flight = near();
    flight.deck.counted.plan.command(&PlanCommand::Stop);
    none(flight);
}

/// The seconds are those over the ground, here against a wind of some 45 knots.
///
/// [2: ADD-297]
#[test]
fn the_wind_is_in_the_seconds() {
    let mut flight = on_the_first_leg(&corner);
    flight.says.nose_deg = Some(10.0);
    flight.says.mach = Some(0.25);
    fly_until(&mut flight, is_counted);
    let nm = fly_until(&mut flight, |cue| !is_counted(cue));
    assert!((nm - 1.0 / 3.0).abs() < 0.05, "{nm}");
}

/// The rest of the turn belongs to the next leg, of which the box tells by then.
///
/// [2: ADD-297]
#[test]
fn on_the_next_leg_nothing_is_said_of_the_turn_any_more() {
    let mut flight = on_the_first_leg(&corner);
    fly_until(&mut flight, is_counted);
    for _ in 0..200 {
        flight.fly(STEP_NM / 2.0);
        if flight.goal() == "TWO" {
            assert_eq!(shown(&flight).cue, None);
            return;
        }
    }
    panic!("{}", flight.goal());
}

/// A simulator puts the aircraft back by ten miles while it turns, and says nothing of it.
///
/// [2: ADD-297 invalid]
#[test]
fn far_from_the_turn_nothing_is_said_of_it() {
    let mut flight = on_the_first_leg(&corner);
    fly_until(&mut flight, |cue| {
        cue.is_some_and(|cue| cue.seconds.is_none())
    });
    flight.at = flight.at.map(|at| at.moved(180.0, 10.0));
    flight.step();
    assert_eq!((flight.goal(), shown(&flight).cue), ("ONE", None));
}

/// The way up is only reckoned, so nobody knows when the turn at its end comes.
#[test]
fn nothing_is_counted_down_to_an_altitude() {
    let place = LatLon::new(0.3, 0.5);
    let east = NavPoint::new(Ident::new("DEPB").unwrap(), PointKind::Fix, place);
    let mut flight = departs_to(Code::Fa, east);
    flight.says.east_deg = Some(0.0);
    flight.says.altitude_ft = Some(1_000.0);
    for _ in 0..600 {
        flight.fly(STEP_NM / 2.0);
        if flight.goal() == "DEPB" {
            return;
        }
        assert_eq!(shown(&flight).cue, None);
        let climbed = flight.says.altitude_ft.map(|feet| feet + 5.0);
        flight.says.altitude_ft = climbed;
    }
    panic!("{}", flight.goal());
}
