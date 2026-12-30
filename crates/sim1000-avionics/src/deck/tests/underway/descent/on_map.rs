// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The way down on the maps: where it begins and ends, and the altitudes beside the points of the plan.

use super::super::direct_to::{BOTH, Crew};
use super::counts::{NO_ROLE, procedure};
use super::page::LEAD;
use super::*;
use crate::map::Route;
use crate::plan_list::CursorOn;
use crate::vertical_navigation::{Constraint, ConstraintKind, PointAltitude};

use ConstraintKind::{Designated, Own, Published};

const ONE: LatLon = LatLon::new(1.0, 0.0);

/// How far before ONE the way down begins and ends on the maps, nautical miles.
fn turns(route: &Route) -> [Option<f64>; 2] {
    [route.top, route.bottom].map(|spot| {
        let at = spot?.place();
        assert!(at.lon_deg.abs() < 1e-6, "{at:?}");
        Some((ONE.lat_deg - at.lat_deg) * 60.0)
    })
}

/// The places are told on the sphere, where a degree is a little more than sixty miles.
#[track_caller]
fn assert_turns(flight: &Flight, wanted: [Option<f64>; 2]) {
    let is = turns(&flight.layers.route);
    let is_it = |(is, wanted): (&Option<f64>, &Option<f64>)| match (is, wanted) {
        (Some(is), Some(wanted)) => (is - wanted).abs() < 0.05,
        (None, None) => true,
        _ => false,
    };
    assert!(is.iter().zip(&wanted).all(is_it), "{is:?} for {wanted:?}");
}

/// It begins on the leg, as far before ONE as the usual path from the altitude of the aircraft is long, and ends there.
/// Once it is under way its beginning is gone.
///
/// [2: MAP-291 normal]
#[test]
fn the_descent_begins_and_ends_on_the_line() {
    let mut flight = down();
    let _far = flight.told_at(40.0, 5_000.0);
    assert_turns(&flight, [Some(TOP_NM), Some(0.0)]);
    // From twice as high it is twice as far.
    flight.now = flight.now.after(Duration::from_secs(1));
    let _higher = flight.told_at(39.0, 7_000.0);
    assert_turns(&flight, [Some(2.0 * TOP_NM), Some(0.0)]);
    let _begun = flight.told_at(TOP_NM - 0.5, 5_000.0);
    assert_turns(&flight, [None, Some(0.0)]);
    // On the ground of it the end stays until the waypoint is passed.
    let _down = flight.told_at(0.5, 3_000.0);
    assert_turns(&flight, [None, Some(0.0)]);
}

/// Neither is there without a way down that the crew can follow, and both are back with it, in the same step.
///
/// [2: MAP-291 invalid]
#[test]
fn without_a_way_down_there_is_neither() {
    let there = [Some(TOP_NM), Some(0.0)];
    let mut flight = down().on_the_page();
    let _far = flight.told_at(40.0, 5_000.0);
    assert_turns(&flight, there);
    for wanted in [[None; 2], there] {
        flight.work_on(Display::MultiFunction, &[LEAD]);
        flight.step();
        assert_turns(&flight, wanted);
    }
    // One that is as low already has nowhere to go down.
    let mut low = down();
    let _low = low.told_at(40.0, 3_000.0);
    assert_turns(&low, [None; 2]);
    flight.says.altitude_ft = None;
    flight.step();
    assert_turns(&flight, [None; 2]);
    flight.says.altitude_ft = Some(5_000.0);
    flight.at = None;
    flight.step();
    assert_turns(&flight, [None; 2]);
    // More than ten miles beside the course.
    let _back = flight.told_at(40.0, 5_000.0);
    assert_turns(&flight, there);
    flight.at = flight.at.map(|at| at.moved(90.0, 10.1));
    flight.step();
    assert_turns(&flight, [None; 2]);
}

/// The way down goes round the corner before its end, and its beginning lies on the leg before.
///
/// [2: MAP-291 limit]
#[test]
fn a_descent_over_a_corner_begins_on_the_leg_before() {
    let mut flight = Flight::new(&[&corner]);
    flight.activate(1);
    flight.set_altitude(2, at(3_000.0));
    flight.at = Some(LatLon::new(0.01, 0.0));
    flight.says.altitude_ft = Some(5_000.0);
    flight.step();
    let route = &flight.layers.route;
    // From ONE to TWO it is a tenth of a degree to the east.
    let long = LatLon::new(0.1, 0.0).distance_nm(LatLon::new(0.1, 0.1));
    let top = route.top.unwrap().place();
    assert!(top.lon_deg.abs() < 1e-6, "{top:?}");
    let before = top.distance_nm(LatLon::new(0.1, 0.0));
    assert!((before - (TOP_NM - long)).abs() < 0.05, "{before}");
    let bottom = route.bottom.unwrap().place();
    assert!(
        bottom.distance_nm(LatLon::new(0.1, 0.1)) < 1e-3,
        "{bottom:?}"
    );
}

/// With an altitude five miles before the waypoint both lie five miles sooner, until that place is passed. The altitude
/// stands at the waypoint.
///
/// [2: MAP-291] [2: MAP-292]
#[test]
fn a_direct_course_with_an_altitude_lies_on_the_maps() {
    use Act::{DirectTo, Enter, LargeFms, SmallFms};
    for on in BOTH {
        let mut flight = down();
        flight.set_altitude(1, CrewAltitude::Off);
        let _far = flight.told_at(20.0, 5_000.0);
        let mut crew = Crew::with(on, &[]);
        crew.flight = flight;
        crew.work(&[DirectTo, LargeFms(3)]);
        // Three thousand feet, and five miles.
        crew.work(&[SmallFms(1), LargeFms(1), SmallFms(3), Enter]);
        crew.work(&[SmallFms(1), LargeFms(2), SmallFms(5), Enter, Enter]);
        let mut flight = crew.flight;
        flight.step();
        assert_turns(&flight, [Some(5.0 + TOP_NM), Some(5.0)]);
        assert_eq!(constraints(&flight), [("ONE", own(3_000.0))]);
        let _begun = flight.told_at(10.0, 4_600.0);
        assert_turns(&flight, [None, Some(5.0)]);
        // The line is drawn anew within a second.
        flight.now = flight.now.after(Duration::from_secs(1));
        let _behind = flight.told_at(4.0, 4_500.0);
        assert_turns(&flight, [None, Some(0.0)]);
        assert_eq!(constraints(&flight), [("ONE", own(3_000.0))]);
    }
}

/// The altitudes of the points on the maps, with the names of those.
fn constraints(flight: &Flight) -> Vec<(&str, Constraint)> {
    let points = flight.layers.route.points.iter();
    let points = points.filter_map(|point| {
        let ident = match &point.name.end {
            crate::leg_name::LegEnd::Point(ident) => ident.as_str(),
            _ => "",
        };
        Some((ident, point.constraint?))
    });
    points.collect()
}

fn own(ft: f64) -> Constraint {
    Constraint {
        altitude: Feet(ft),
        bounds: [true; 2],
        kind: Own,
        is_barred: false,
    }
}

/// Those of an arrival that count by themselves, those of a departure to which no way leads down, and those of the crew
/// are told apart, each with its bounds. Behind its point an altitude goes.
///
/// [2: MAP-292 normal]
#[test]
fn every_point_ahead_has_its_altitude() {
    use AltitudeLimit::{At, AtOrAbove, AtOrBelow, Between};
    use ProcedureKind::{Arrival, Departure};
    for (kind, comes_from) in [(Arrival, Designated), (Departure, Published)] {
        for (limit, bounds) in [
            (At(5_000.0), [true, true]),
            (AtOrAbove(5_000.0), [false, true]),
            (AtOrBelow(5_000.0), [true, false]),
            (Between(5_000.0, 7_000.0), [false, true]),
        ] {
            let mut flight = procedure(kind, [Some(limit), None], NO_ROLE);
            flight.step();
            let published = Constraint {
                altitude: Feet(5_000.0),
                bounds,
                kind: comes_from,
                is_barred: false,
            };
            assert_eq!(constraints(&flight), [("FIRST", published)]);
            let first = flight.place("FIRST");
            flight.set_altitude(first, at(6_000.0));
            flight.step();
            assert_eq!(constraints(&flight), [("FIRST", own(6_000.0))]);
            flight.set_altitude(first, CrewAltitude::Level(180));
            flight.step();
            let level = Constraint {
                altitude: CrossingAltitude::Level(180),
                ..own(0.0)
            };
            assert_eq!(constraints(&flight), [("FIRST", level)]);
            flight.activate(first + 1);
            flight.step();
            assert_eq!(constraints(&flight), []);
        }
    }
}

/// An altitude above the one before it cannot be flown, and is told so.
///
/// [2: MAP-292 invalid]
#[test]
fn an_altitude_that_cannot_be_flown_is_barred() {
    let limits = [4_000.0, 6_000.0].map(|ft| Some(AltitudeLimit::At(ft)));
    let mut flight = procedure(ProcedureKind::Arrival, limits, NO_ROLE);
    flight.step();
    let barred: Vec<_> = constraints(&flight)
        .into_iter()
        .map(|(ident, its)| (ident, its.is_barred))
        .collect();
    assert_eq!(barred, [("FIRST", false), ("LAST", true)]);
}

/// The crew goes down at once to the point behind the one ahead. The altitude there is passed over, on the maps as in
/// the list of the plan.
///
/// [2: MAP-292 invalid]
#[test]
fn an_altitude_ahead_that_is_passed_over_is_barred() {
    let limits = [5_000.0, 4_000.0].map(|ft| Some(AltitudeLimit::At(ft)));
    let mut flight = procedure(ProcedureKind::Arrival, limits, NO_ROLE).on_the_page();
    let first = flight.place("FIRST");
    flight.set_altitude(first, at(6_000.0));
    flight.step();
    let bars = |flight: &Flight| {
        let all = constraints(flight).into_iter();
        let bars = all.map(|(ident, its)| (ident.to_owned(), its.is_barred));
        bars.collect::<Vec<_>>()
    };
    assert_eq!(
        bars(&flight),
        [("FIRST".to_owned(), false), ("LAST".to_owned(), false)]
    );
    let on = Display::MultiFunction;
    flight.work_on(on, &[Act::PushFms]);
    let is_there = (0..9).any(|_| {
        let is_there = flight.cursor() == (String::from("LAST"), CursorOn::Name);
        if !is_there {
            flight.work_on(on, &[Act::LargeFms(1)]);
        }
        is_there
    });
    assert!(is_there);
    flight.work_on(on, &[Act::Softkey(8), Act::Enter]);
    // The line is drawn anew within a second.
    flight.now = flight.now.after(Duration::from_secs(1));
    flight.step();
    let in_the_list = flight.altitudes().into_iter();
    let in_the_list = in_the_list.filter_map(|altitude| match altitude {
        PointAltitude::Counts { is_barred, .. } => Some(is_barred),
        _ => None,
    });
    assert_eq!(in_the_list.collect::<Vec<_>>(), [true, false]);
    assert_eq!(
        bars(&flight),
        [("FIRST".to_owned(), true), ("LAST".to_owned(), false)]
    );
}
