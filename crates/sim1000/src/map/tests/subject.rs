// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The maps beside the boxes of a page, and what they are about.

use sim1000_avionics::map::{Mark, Preview, Room, ShortName, Subject};

use super::*;
use crate::colours::AMBER;

const DARK: Rgba8 = Rgba8::rgb(62, 70, 80);
const GREY: Rgba8 = Rgba8::rgb(190, 194, 197);
/// Where the middle of the ring is on them.
const RINGS: [(Room, [f32; 2]); 2] = [
    (Room::BesideColumn, [446.0, 393.0]),
    (Room::BesidePlan, [373.0, 393.0]),
];

/// The sign of a waypoint of which nothing else is known.
const fn plain(kind: PointKind) -> Sign {
    Sign {
        kind,
        is_towered: false,
        has_services: false,
        is_soft: false,
        sends: None,
        letter: None,
    }
}

fn mark(name: &str, kind: PointKind, at: Spot) -> Mark {
    Mark {
        at,
        name: ShortName::of(name),
        sign: plain(kind),
    }
}

fn about(room: Room, subject: Subject) -> Map {
    Map {
        room,
        subject,
        ..map()
    }
}

fn point(name: &str, at: Spot) -> RoutePoint {
    RoutePoint {
        at,
        waypoint: Some((Ident::new(name).unwrap(), plain(PointKind::Fix))),
        is_overflown: false,
        is_active: false,
    }
}

/// The middle of the aircraft's sign, which is between its foremost and its last corners.
fn aircraft(seen: &[Seen]) -> Option<[f32; 2]> {
    let bodies = areas(seen, WHITE);
    let body = bodies.iter().find(|body| body.len() > 4)?;
    let middle = |axis: usize| {
        let along = || body.iter().map(|at| at[axis]);
        (along().fold(f32::MIN, f32::max) + along().fold(f32::MAX, f32::min)) / 2.0
    };
    Some([middle(0), middle(1)])
}

/// The cross in the middle of a map that is not about the aircraft.
fn crosses(seen: &[Seen]) -> Vec<[f32; 2]> {
    let arms = chains(seen, GREY, 1.5);
    let middles = arms.iter().map(|arm| {
        let [from, to] = [arm[0], arm[arm.len() - 1]];
        [(from[0] + to[0]) / 2.0, (from[1] + to[1]) / 2.0]
    });
    middles.collect()
}

/// The ground lies beneath the whole of such a map and no farther, with the ring in the middle of it.
///
/// [2: MAP-039]
#[test]
fn a_map_leaves_the_boxes_their_room() {
    for ((room, ring), right_edge) in RINGS.into_iter().zip([740.0, 590.0]) {
        let map = about(room, Subject::Aircraft);
        let seen = shows(&map, &Layers::NONE);
        assert!(seen.iter().any(|one| {
            one.colour == WHITE && one.shape == Shape::Arc(ring, 174.0, [0.0, 360.0])
        }));
        let shown = MultiFunctionDisplay {
            map: Some(map),
            ..MultiFunctionDisplay::default()
        };
        let mut face = MultiFunctionFace::new().unwrap();
        let frame = face.frame(&shown, &Layers::NONE).unwrap();
        let view = frame.maps().next().unwrap();
        assert_eq!((view.rect.x, view.rect.right()), (152.0, right_edge));
        let MapContent::TopDown(view) = view.content else {
            panic!("{view:?}");
        };
        let at = view.projection.project(HERE.lat_deg, HERE.lon_deg);
        assert_at([at.x, at.y], ring);
    }
}

/// It stands on a dark disc in the middle with its name above, and the aircraft where it is.
///
/// [2: MAP-276]
#[test]
fn the_waypoint_of_a_page_is_in_the_middle_of_its_map() {
    let there = off(90.0, 10.0);
    for (kind, name) in [
        (PointKind::Airport, "KAAA"),
        (PointKind::Fix, "CROSS"),
        (PointKind::Vor, "VVV"),
        (PointKind::User, "MINE"),
    ] {
        let subject = Subject::Waypoint(mark(name, kind, there));
        let seen = shows(&about(Room::BesideColumn, subject), &Layers::NONE);
        let discs = seen.iter().filter(|one| one.colour == DARK);
        let discs: Vec<_> = discs.map(|one| &one.shape).collect();
        let [Shape::Disc(at, 14.0)] = discs[..] else {
            panic!("{discs:?}");
        };
        assert_at(*at, [446.0, 393.0]);
        let words = texts(&seen, BLACK);
        let (_, name_at) = words.iter().find(|(word, _)| word == name).unwrap();
        assert!((name_at[0] - 446.0).abs() < 0.5 && (name_at[1] - 370.5).abs() < 1.0);
        let west = aircraft(&seen).unwrap();
        assert!(
            (west[0] - (446.0 - 174.0 * 10.0 / 25.0)).abs() < 2.0,
            "{west:?}"
        );
        assert!((west[1] - 393.0).abs() < 5.0, "{west:?}");
        let crosses = crosses(&seen);
        assert_eq!(crosses.len(), 2);
        crosses
            .into_iter()
            .for_each(|at| assert_at(at, [446.0, 393.0]));
    }
    // A map about the aircraft has none of it.
    let seen = shows(&about(Room::BesideColumn, Subject::Aircraft), &Layers::NONE);
    assert!(crosses(&seen).is_empty());
    assert!(!seen.iter().any(|one| one.colour == DARK));
}

/// The words that stand for the whole map elsewhere are at the foot of this one, and nothing says where the aircraft
/// could be.
///
/// [2: MAP-278]
#[test]
fn a_waypoint_stays_on_the_map_when_the_aircraft_is_lost() {
    let subject = Subject::Waypoint(mark("KAAA", PointKind::Airport, off(90.0, 10.0)));
    let map = Map {
        at: Placed::Measured(None),
        ..about(Room::BesideColumn, subject)
    };
    let seen = shows(&map, &Layers::NONE);
    assert_eq!(aircraft(&seen), None);
    assert!(texts(&seen, BLACK).iter().any(|(word, _)| word == "KAAA"));
    let words = texts(&seen, AMBER);
    let (word, at) = &words[0];
    assert_eq!((words.len(), word.as_str()), (1, "NO GPS POSITION"));
    assert!(at[1] > 600.0 && at[1] < 738.0, "{at:?}");
    assert!(
        texts(
            &shows(&about(Room::BesideColumn, subject), &Layers::NONE),
            AMBER
        )
        .is_empty()
    );
}

/// Whether these are the corners of a square two units wide.
fn is_dot(corners: &[[f32; 2]]) -> bool {
    [0, 1]
        .iter()
        .all(|axis| ((corners[0][*axis] - corners[2][*axis]).abs() - 2.0).abs() < 0.01)
}

/// A dashed line leads to the waypoint with the arrow. The aircraft stays in the middle.
///
/// [2: MAP-276 limit]
#[test]
fn a_dashed_line_leads_to_the_nearest_waypoint() {
    let subject = Subject::Nearest(mark("KAAA", PointKind::Airport, off(90.0, 15.0)));
    let seen = shows(&about(Room::BesideColumn, subject), &Layers::NONE);
    let end = 446.0 + 174.0 * 15.0 / 25.0;
    // The frame of the box with the range has more corners.
    let mut dashes = chains(&seen, WHITE, 2.0);
    dashes.retain(|dash| dash.len() == 2);
    assert!(dashes.len() >= 9, "{}", dashes.len());
    let mut last = 0.0;
    for dash in &dashes {
        let [from, to] = [dash[0], dash[1]];
        let is_level = (from[1] - 393.0).abs() < 1.0;
        assert!((to[0] - from[0] - 5.0).abs() < 0.1 && is_level, "{dash:?}");
        assert!(from[0] > last && from[0] > 440.0 && to[0] < end + 6.0);
        last = to[0] + 2.0;
    }
    // A dot stands in the middle between one and the next.
    let dots = areas(&seen, WHITE).into_iter();
    let dots: Vec<_> = dots.filter(|dot| dot.len() == 4 && is_dot(dot)).collect();
    for pair in dashes.windows(2) {
        let between = [(pair[0][1][0] + pair[1][0][0]) / 2.0, 393.0];
        let is_there = |dot: &&Vec<[f32; 2]>| {
            let [x, y] = [0, 1].map(|axis| (dot[0][axis] + dot[2][axis]) / 2.0);
            (x - between[0]).abs() < 0.1 && (y - between[1]).abs() < 1.0
        };
        assert_eq!(dots.iter().filter(is_there).count(), 1, "{between:?}");
    }
    let at = aircraft(&seen).unwrap();
    assert!((at[0] - 446.0).abs() < 1.0);
    assert!(crosses(&seen).is_empty());
    let lost = Map {
        at: Placed::Measured(None),
        ..about(Room::BesideColumn, subject)
    };
    assert!(chains(&shows(&lost, &Layers::NONE), WHITE, 2.0).is_empty());
}

/// What the crew looks at takes the place of the flight plan, in the colour of legs that nobody flies.
///
/// [2: MAP-277 normal]
#[test]
fn a_way_that_is_looked_at_stands_for_the_plan() {
    let route = |name: &str, course_deg: f64, stands| {
        let there = off(course_deg, 10.0);
        let line = Line::Straight([Spot::of(HERE), there]);
        Route::of([piece(line, Along::Course, stands)], [point(name, there)])
    };
    let mut layers = Layers {
        route: route("PLAN", 0.0, Stands::Active),
        preview: Preview::NONE,
        marks: Marks::of([], []),
    };
    layers.preview.route = route("LOOK", 90.0, Stands::Ahead);
    for (subject, name, colour) in [
        (Subject::Aircraft, "PLAN", MAGENTA),
        (Subject::Preview(HERE), "LOOK", WHITE),
    ] {
        let seen = shows(&about(Room::BesidePlan, subject), &layers);
        let names: Vec<_> = texts(&seen, BLACK)
            .into_iter()
            .map(|(word, _)| word)
            .collect();
        assert!(names.contains(&name.to_owned()));
        assert_eq!(names.contains(&"PLAN".to_owned()), name == "PLAN");
        assert_eq!(names.contains(&"LOOK".to_owned()), name == "LOOK");
        assert_eq!(chains(&seen, colour, 5.0).len(), 1);
        assert_eq!(
            chains(&seen, MAGENTA, 5.0).len(),
            usize::from(name == "PLAN")
        );
        assert_eq!(crosses(&seen).len(), if name == "LOOK" { 2 } else { 0 });
    }
}

/// The waypoint that the map is about has one symbol and one name, also when it is in the plan and in the database,
/// and no other name is written over its own.
#[test]
fn the_waypoint_in_the_middle_is_there_once() {
    let there = off(90.0, 10.0);
    let its = mark("KAAA", PointKind::Airport, there);
    // So far to the north that its name would stand where that of the airport does.
    let other = mark("NNN", PointKind::Vor, off(80.0, 10.0));
    let map = about(Room::BesideColumn, Subject::Waypoint(its));
    for planned in [None, Some(point("KAAA", there))] {
        let with = |marks: &[Mark]| {
            let layers = Layers {
                route: Route::of([], planned),
                preview: Preview::NONE,
                marks: Marks::of(marks.iter().copied(), []),
            };
            shows(&map, &layers)
        };
        let seen = with(&[its, other]);
        assert_eq!(seen, with(&[other]));
        let count = |name: &str| {
            let is_it = |one: &&Seen| matches!(&one.shape, Shape::Text(word, ..) if word == name);
            seen.iter().filter(is_it).count()
        };
        assert_eq!((count("KAAA"), count("NNN")), (1, 0));
    }
}
