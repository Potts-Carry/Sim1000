// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::earth::LatLon;
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::navigation_map::RANGES;

use super::*;
use crate::flight_display::flight_plan::tests::ident;
use crate::seen::{At, Seen, Shape, areas, lines, near, right, texts};

const HERE: LatLon = LatLon::new(39.0, -95.0);

/// Over HERE with the ring at 15 miles, nose to the north, and without a plan.
fn map() -> NavigationMap {
    NavigationMap {
        reach: Reach::Miles(15.0),
        at: Some(HERE),
        nose_deg: Some(0.0),
        points: [None; sim1000_avionics::flight_plan::LEGS],
        flown_from: None,
    }
}

fn point(name: &str, at: LatLon) -> MapPoint {
    MapPoint {
        at,
        ident: ident(name),
        is_of_crew: false,
        is_joined: true,
        is_active: false,
    }
}

fn told(map: NavigationMap) -> Vec<Seen> {
    let shown = MultiFunctionDisplay {
        map: Some(map),
        ..MultiFunctionDisplay::default()
    };
    let without = right(&MultiFunctionDisplay::default()).len();
    let mut scenes = right(&shown);
    assert_eq!(scenes.len(), without + 1);
    scenes.pop().unwrap()
}

fn all(seen: &[Seen], colour: Rgba8) -> Vec<String> {
    let texts = texts(seen, colour).into_iter();
    texts.map(|(word, _)| word).collect()
}

/// The way that all lines of one kind go together.
fn ends(seen: &[Seen], colour: Rgba8, wide: f32) -> Option<[At; 2]> {
    let lines = lines(seen, colour, wide);
    for [one, next] in lines.array_windows() {
        assert!(near(one[1], next[0]), "{one:?} {next:?}");
    }
    Some([lines.first()?[0], lines.last()?[1]])
}

/// [2: MAP-035] [2: MAP-036] [2: MAP-037] [2: MAP-013] [2: MAP-068] [2: MAP-069]
#[test]
fn the_ring_has_its_range_and_north_is_up() {
    let seen = told(map());
    let ring = |seen: &&Seen| matches!(seen.shape, Shape::Arc([587.0, 393.0], 174.0, _));
    assert_eq!(seen.iter().find(ring).unwrap().colour, WHITE);
    assert_eq!(all(&seen, CYAN), ["15", "NM", "NORTH UP"]);
    for (reach, figure, unit) in [
        (Reach::Miles(7.5), "7.5", "NM"),
        (Reach::Feet(250.0), "250", "FT"),
        (Reach::Miles(1_000.0), "1000", "NM"),
    ] {
        let seen = told(NavigationMap { reach, ..map() });
        assert_eq!(all(&seen, CYAN), [figure, unit, "NORTH UP"]);
    }
}

/// The figure begins in the box and not before it, however wide the range is.
///
/// [2: MAP-013]
#[test]
fn every_range_has_room_in_its_box() {
    for reach in RANGES {
        let seen = told(NavigationMap { reach, ..map() });
        let (_, begins) = texts(&seen, CYAN)[0].clone();
        let is_box = |area: &&Vec<At>| area.iter().all(|at| (250.0..290.0).contains(&at[1]));
        let boxes = areas(&seen, GROUND);
        let left = |area: &Vec<At>| area.iter().map(|at| at[0]).fold(f32::MAX, f32::min);
        let left = boxes.iter().find(is_box).map(left).unwrap();
        assert!(begins[0] - left >= REACH_ROOM - 0.1, "{reach:?}: {left}");
    }
}

/// A place 15 miles to the north lies on the ring, and so does one to the east.
///
/// [2: MAP-011] [2: MAP-013]
#[test]
fn the_active_leg_is_magenta_and_the_others_are_white() {
    let mut map = map();
    let [north, east] = [0.0, 90.0].map(|deg| HERE.moved(deg, 15.0));
    map.points[0] = Some(MapPoint {
        is_joined: false,
        ..point("HERE", HERE)
    });
    map.points[1] = Some(MapPoint {
        is_active: true,
        ..point("NORTH", north)
    });
    map.points[2] = Some(point("EAST", east));
    map.flown_from = Some(HERE);
    let seen = told(map);
    let is_near = |a: At, b: [f32; 2]| (a[0] - b[0]).hypot(a[1] - b[1]) < 1.0;
    let [from, to] = ends(&seen, MAGENTA, ACTIVE).unwrap();
    assert!(is_near(from, [587.0, 393.0]) && is_near(to, [587.0, 219.0]));
    let [from, to] = ends(&seen, WHITE, OTHER).unwrap();
    assert!(is_near(from, [587.0, 219.0]) && is_near(to, [761.0, 393.0]));
    assert_eq!(all(&seen, MAGENTA), ["NORTH"]);
    assert_eq!(all(&seen, BLACK), ["HERE", "EAST", "N"]);
}

/// The white line of the leg would lie under the magenta one, and a leg that is flown direct to its point does
/// not come from the point before it.
#[test]
fn where_a_leg_begins_nowhere_there_is_no_line() {
    let mut map = map();
    map.points[0] = Some(point("HERE", HERE));
    map.points[1] = Some(MapPoint {
        is_active: true,
        ..point("NORTH", HERE.moved(0.0, 15.0))
    });
    map.points[2] = Some(MapPoint {
        is_joined: false,
        ..point("EAST", HERE.moved(90.0, 15.0))
    });
    let seen = told(map);
    assert_eq!(ends(&seen, WHITE, OTHER), None);
    assert_eq!(ends(&seen, MAGENTA, ACTIVE), None);
}

/// [2: MAP-126]
#[test]
fn a_waypoint_of_the_crew_is_an_orange_square() {
    let mut map = map();
    map.points[0] = Some(MapPoint {
        is_of_crew: true,
        ..point("CREEK", HERE.moved(90.0, 15.0))
    });
    let square = areas(&told(map), Rgba8::rgb(234, 127, 44));
    assert_eq!(square.len(), 1);
    let middle = square[0].iter().map(|at| at[0]).sum::<f32>() / 4.0;
    assert!((middle - 761.0).abs() < 1.0, "{middle}");
}

/// The nose is seven units before the middle.
///
/// [2: MAP-010] [2: MAP-206]
#[test]
fn the_aircraft_points_where_its_nose_does() {
    let nose = |nose_deg| {
        let seen = told(NavigationMap { nose_deg, ..map() });
        let bodies = areas(&seen, WHITE);
        bodies.first().map(|body| {
            let [a, b] = [body[0], body[1]];
            [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]
        })
    };
    assert!(near(nose(Some(0.0)).unwrap(), [587.0, 386.0]));
    assert!(near(nose(Some(90.0)).unwrap(), [594.0, 393.0]));
    assert_eq!(nose(None), None);
    // Without a nose a disc is in its place.
    let disc = |nose_deg| {
        let seen = told(NavigationMap { nose_deg, ..map() });
        seen.iter()
            .any(|seen| seen.shape == Shape::Disc([587.0, 393.0], 18.5))
    };
    assert_eq!([Some(0.0), None].map(disc), [false, true]);
}

/// [2: MAP-220]
#[test]
fn without_a_position_the_map_says_so() {
    let mut map = map();
    map.points[0] = Some(point("HERE", HERE));
    map.flown_from = Some(HERE);
    map.at = None;
    let seen = told(map);
    assert_eq!(all(&seen, AMBER), ["NO GPS POSITION"]);
    assert_eq!(all(&seen, BLACK), ["N"]);
    assert_eq!(all(&seen, CYAN), ["NORTH UP"]);
}
