// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the database has, as it stands on the map.

use core::ops::ControlFlow;
use core::time::Duration;

use avionics_base::navdata::{EmptyNavDb, Found, NavDb, NavDbError, NavPoint, NavaidKind};
use avionics_base::readings::{Message, Position, Readings, UnitKind};
use avionics_base::step::{Events, HandedOver};
use avionics_base::time::Time;
use sim1000_avionics::deck::{Deck, Lent};
use sim1000_avionics::map::{Airway, Mark, ShortName};
use sim1000_avionics::waypoint::Letter;

use super::*;
use crate::colours::ORANGE;
use crate::seen::is;

const NAME: Rgba8 = Rgba8::rgb(205, 210, 212);
const LOW: Rgba8 = Rgba8::rgb(150, 154, 156);
const HIGH: Rgba8 = Rgba8::rgb(56, 100, 50);
const PLATE: Rgba8 = Rgba8::rgb(184, 188, 190);
pub(super) const TEAL: Rgba8 = Rgba8::rgb(20, 130, 130);

pub(super) fn mark(name: &str, kind: PointKind, [course_deg, nm]: [f64; 2]) -> Mark {
    let sends = (kind == PointKind::Vor).then_some(NavaidKind::Vor);
    let point = NavPoint {
        longest_runway_ft: Some(9_000.0),
        ..NavPoint::new(Ident::new(name).unwrap(), kind, HERE.moved(course_deg, nm))
    };
    Mark {
        at: Spot::of(point.at),
        name: ShortName::of(name),
        sign: Sign::of(&point, sends),
    }
}

fn airway(name: &str, is_high: bool, ends: [[f64; 2]; 2]) -> Airway {
    let [from, to] = ends;
    Airway {
        route: ShortName::of(name),
        is_high,
        ends: [
            mark("FROM", PointKind::Fix, from),
            mark("TO", PointKind::Fix, to),
        ],
    }
}

fn marked(map: &Map, marks: impl IntoIterator<Item = Mark>) -> Vec<Seen> {
    with(map, Route::of([], []), Marks::of(marks, []))
}

/// Where the middle of a word stands, but for its width.
fn high_of(seen: &[Seen], word: &str) -> Option<f32> {
    let words = texts(seen, NAME);
    words
        .iter()
        .find(|(text, _)| text == word)
        .map(|(_, at)| at[1])
}

/// A symbol stands at its place with its name above it, on a map that is turned too.
///
/// [2: MAP-271]
#[test]
fn a_symbol_stands_at_its_place_below_its_name() {
    for up_deg in [0.0, 90.0] {
        let map = Map { up_deg, ..map() };
        let its = [
            mark("KAAA", PointKind::Airport, [up_deg, 10.0]),
            mark("VOR", PointKind::Vor, [up_deg + 180.0, 10.0]),
        ];
        let seen = marked(&map, its);
        let up = 393.0 - 174.0 * 10.0 / 25.0;
        let down = 393.0 + 174.0 * 10.0 / 25.0;
        let disc = seen.iter().find_map(|one| match one.shape {
            Shape::Disc(at, 8.0) => Some(at),
            _ => None,
        });
        assert_at(disc.unwrap(), [587.0, up]);
        assert!((high_of(&seen, "KAAA").unwrap() - (up - 19.5)).abs() < 1.0);
        assert!((high_of(&seen, "VOR").unwrap() - (down - 14.0)).abs() < 1.0);
    }
}

/// How wide and how high the areas and dots of this colour are together.
fn size(seen: &[Seen], colour: Rgba8) -> [f32; 2] {
    let dots = seen.iter().filter(|one| one.colour == colour);
    let dots = dots.filter_map(|one| match one.shape {
        Shape::Disc([x, y], radius) => Some([[x - radius, y - radius], [x + radius, y + radius]]),
        _ => None,
    });
    let corners: Vec<_> = areas(seen, colour)
        .into_iter()
        .flatten()
        .chain(dots.flatten())
        .collect();
    [0, 1].map(|axis| {
        let along = || corners.iter().map(|at| at[axis]);
        along().fold(f32::MIN, f32::max) - along().fold(f32::MAX, f32::min)
    })
}

/// [2: MAP-126, MAP-147, MAP-148]
#[test]
fn the_symbols_are_as_large_as_in_the_table() {
    let purple = crate::waypoint_sign::PURPLE;
    for (kind, colour, wide, high) in [
        (PointKind::User, ORANGE, 10.0, 10.0),
        (PointKind::Fix, CYAN, 13.0, 7.0),
        (PointKind::Ndb, purple, 17.0, 17.0),
    ] {
        let seen = marked(&map(), [mark("NAME", kind, [90.0, 12.0])]);
        let [x, y] = size(&seen, colour);
        assert!(
            (x - wide).abs() < 0.7 && (y - high).abs() < 0.7,
            "{kind:?} {x} {y}"
        );
    }
    let seen = marked(&map(), [mark("NAME", PointKind::User, [90.0, 12.0])]);
    let rim = areas(&seen, BLACK)
        .into_iter()
        .find(|area| area[0][0] > 640.0);
    let rim = rim.unwrap();
    assert!((rim[2][0] - rim[0][0] - 12.0).abs() < 0.01);
}

/// Only near the ground there is room for the names of intersections.
///
/// [2: MAP-271 limit]
#[test]
fn intersections_have_names_at_short_ranges() {
    for (clicks, is_named) in [(-3, true), (-2, false), (0, false)] {
        let map = Map {
            range: MapRange::FIRST.turned(clicks),
            ..map()
        };
        let its = [
            mark("INTER", PointKind::Fix, [30.0, 3.0]),
            mark("NDB", PointKind::Ndb, [210.0, 3.0]),
        ];
        let seen = marked(&map, its);
        assert!(high_of(&seen, "NDB").is_some());
        assert_eq!(
            high_of(&seen, "INTER").is_some(),
            is_named,
            "{:?}",
            map.range
        );
        assert_eq!(areas(&seen, CYAN).len(), 1);
    }
}

/// Of two names that would lie on each other only the first is written, and both symbols are there. One place has one
/// symbol, and a waypoint of the plan has that of the plan.
///
/// [2: MAP-271 limit]
#[test]
fn no_name_lies_on_another() {
    let discs = |seen: &[Seen]| {
        let its = seen
            .iter()
            .filter(|one| matches!(one.shape, Shape::Disc(_, 8.0)));
        its.count()
    };
    let first = mark("FIRST", PointKind::Airport, [90.0, 5.0]);
    let beside = mark("SECOND", PointKind::Airport, [90.0, 5.5]);
    let same = mark("THIRD", PointKind::Airport, [90.0, 5.0]);
    let seen = marked(&map(), [first, beside, same]);
    assert_eq!(discs(&seen), 2);
    let names: Vec<_> = texts(&seen, NAME)
        .into_iter()
        .map(|(text, _)| text)
        .collect();
    assert_eq!(names, ["FIRST"]);
    let planned = RoutePoint {
        at: first.at,
        name: called("FIRST"),
        sign: Some(first.sign),
        is_overflown: false,
        is_active: false,
        constraint: None,
    };
    // Nor on the label of a waypoint of the plan.
    let under = mark("UNDER", PointKind::Airport, [90.0, 6.5]);
    let route = Route::of([], [planned]);
    let seen = with(&map(), route, Marks::of([under], []));
    assert_eq!((discs(&seen), texts(&seen, NAME).len()), (2, 0));
    let seen = with(&map(), route, Marks::of([first], []));
    assert_eq!((discs(&seen), texts(&seen, NAME).len()), (1, 0));
    assert_eq!(
        texts(&seen, BLACK)
            .iter()
            .filter(|(text, _)| text == "FIRST")
            .count(),
        1
    );
}

/// An airway leads from waypoint to waypoint, which are there with it, and its name stands on the middle of what is
/// seen of it in a light box. Low and high ones are told apart.
///
/// [2: MAP-183, MAP-184]
#[test]
fn an_airway_leads_from_waypoint_to_waypoint() {
    for (name, is_high, colour) in [("V12", false, LOW), ("J80", true, HIGH)] {
        let its = airway(name, is_high, [[270.0, 20.0], [90.0, 20.0]]);
        let seen = with(&map(), Route::of([], []), Marks::of([], [its]));
        let way = &chains(&seen, colour, 1.0)[0];
        let wide = 174.0 * 20.0 / 25.0;
        assert!((way[0][0] - (587.0 - wide)).abs() < 1.0, "{way:?}");
        assert!((way[way.len() - 1][0] - (587.0 + wide)).abs() < 1.0);
        assert_eq!(areas(&seen, CYAN).len(), 2);
        let plate = &areas(&seen, PLATE)[0];
        let middle = (plate[0][0] + plate[2][0]) / 2.0;
        assert!((middle - 587.0).abs() < 9.0, "{plate:?}");
        assert!(plate[0][1] < 393.0 && plate[2][1] > 393.0);
        // One that is seen for a short way only has no name, and one from edge to edge has it between them.
        let short = airway(name, is_high, [[270.0, 4.0], [90.0, 4.0]]);
        let seen = with(&map(), Route::of([], []), Marks::of([], [short]));
        assert_eq!(areas(&seen, PLATE).len(), 0);
        let long = airway(name, is_high, [[90.0, 20.0], [90.0, 900.0]]);
        let seen = with(&map(), Route::of([], []), Marks::of([], [long]));
        let plate = &areas(&seen, PLATE)[0];
        assert!(
            plate[0][0] > 587.0 + wide && plate[2][0] < 1_024.0,
            "{plate:?}"
        );
    }
}

/// The rose round a station is as large as the ground makes it, and points to magnetic north where that is known.
///
/// [2: MAP-150] [2: MAP-274 normal] [2: MAP-274 invalid]
#[test]
fn a_station_has_a_rose_that_belongs_to_the_ground() {
    let rose = |clicks: i8, east_deg: Option<f64>| {
        let map = Map {
            range: MapRange::FIRST.turned(clicks),
            east_deg,
            ..map()
        };
        let station = mark("VOR", PointKind::Vor, [0.0, 0.0]);
        let mut marks = Marks::of([station], []);
        marks.has_roses = true;
        let seen = with(&map, Route::of([], []), marks);
        let radius = seen.iter().find_map(|one| match one.shape {
            Shape::Arc(_, radius, _) if one.colour == TEAL => Some(radius),
            _ => None,
        });
        (radius, chains(&seen, TEAL, 1.0))
    };
    let (radius, lines) = rose(-3, Some(90.0));
    let radius = radius.unwrap();
    assert!((radius - 174.0 * 2.5 / 7.5).abs() < 1.5, "{radius}");
    assert_eq!(lines.len(), 37);
    // The last one leads to the north, which is to the right here.
    let [from, to] = lines[36][..] else {
        panic!("{lines:?}")
    };
    assert!((to[0] - from[0] - 0.6 * radius).abs() < 1.0 && (to[1] - from[1]).abs() < 1.0);
    let (_, lines) = rose(-3, None);
    assert_eq!(lines.len(), 36);
    let (larger, _) = rose(-5, None);
    assert!(larger.unwrap() > radius * 1.5);
    assert_eq!(rose(3, None).0, None);
    // Without the setting there is none.
    let seen = marked(&map(), [mark("VOR", PointKind::Vor, [0.0, 0.0])]);
    assert_eq!(chains(&seen, TEAL, 1.0).len(), 0);
}

/// The letter stands in the disc in the place of the runway, also where no runway is paved.
///
/// [2: MAP-272]
#[test]
fn an_airport_can_have_a_letter() {
    for (letter, word) in [
        (Letter::Restricted, "R"),
        (Letter::Heliport, "H"),
        (Letter::Unknown, "?"),
    ] {
        let mut airport = mark("KAAA", PointKind::Airport, [0.0, 0.0]);
        airport.sign.letter = Some(letter);
        airport.sign.is_soft = true;
        let seen = marked(&map(), [airport]);
        assert!(texts(&seen, WHITE).iter().any(|(text, _)| text == word));
        assert!(
            seen.iter()
                .any(|one| matches!(one.shape, Shape::Disc(_, 8.0)))
        );
    }
}

/// A database that cannot be read.
struct Broken;

impl NavDb for Broken {
    fn within(
        &self,
        _: [LatLon; 2],
        _: &[PointKind],
        _: usize,
        _: &mut dyn FnMut(&NavPoint) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        Err(NavDbError::Unreadable)
    }
}

/// The words for a database that cannot be read stand on the map, and what it does not need is there.
///
/// [2: MAP-273 failure]
#[test]
fn it_is_said_when_the_database_fails() {
    let words = |database: &dyn NavDb| {
        let mut deck = Box::<Deck>::default();
        let mut layers = Box::<Layers>::default();
        let events = Events::new();
        let position = Position {
            latitude: is(HERE.lat_deg),
            longitude: is(HERE.lon_deg),
            ..Position::default()
        };
        let mut now = Time::START;
        for _ in 0..4 {
            now = now.after(Duration::from_secs(1));
            let measured = [Message::measured(
                now,
                UnitKind::SatelliteReceiver,
                1,
                position,
            )];
            let readings = Readings {
                position: &measured,
                ..Readings::NONE
            };
            let handed = HandedOver::new(events.last(), &readings);
            let lent = Lent {
                layers: Some(&mut layers),
                ..Lent::default()
            };
            deck.step_with(now, handed, &[], database, lent).unwrap();
        }
        let pages = deck.multi_function_display().unwrap();
        let map = pages.unit.shown().map.unwrap();
        let seen = shows(&map, &layers);
        assert!(!texts(&seen, CYAN).is_empty());
        texts(&seen, AMBER)
    };
    let said = words(&Broken);
    assert_eq!(said.len(), 1);
    assert_eq!(said[0].0, "Navigation database cannot be read.");
    assert_eq!(words(&EmptyNavDb).len(), 0);
}

/// Words at the foot of the map say that not all symbols are there, above those about the plan.
///
/// [2: MAP-270 limit]
#[test]
fn it_is_said_when_symbols_are_missing() {
    let words = |count: usize, legs: usize| {
        let its = (0..count).map(|_| mark("F", PointKind::Fix, [0.0, 5.0]));
        let line = Line::Straight([off(0.0, 1.0), off(0.0, 2.0)]);
        let pieces = (0..legs).map(|_| piece(line, Along::Course, Stands::Ahead));
        texts(
            &with(&map(), Route::of(pieces, []), Marks::of(its, [])),
            AMBER,
        )
    };
    assert_eq!(words(300, 200).len(), 0);
    let both = words(301, 201);
    let of = |word: &str| both.iter().find(|(text, _)| text == word).unwrap().1[1];
    assert!(of("NOT ALL SYMBOLS SHOWN") < of("FLIGHT PLAN NOT SHOWN TO ITS END"));
}
