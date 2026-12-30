// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A map with as much on it as has room: requirements MAP-264 and MAP-270.

use avionics_base::navdata::NavaidKind;
use indicate_instrument_scene::{MAX_SCENE_BYTES, validate_layers};
use sim1000_avionics::altitude_entry::CrossingAltitude;
use sim1000_avionics::map::{Airway, Callouts, Mark, ShortName};
use sim1000_avionics::vertical_navigation::{Constraint, ConstraintKind};
use sim1000_avionics::waypoint::Letter;

use super::marks::mark;
use super::*;
use crate::map::view::View;
use crate::map::way_down::callouts;
use crate::waypoint_sign::PURPLE;

/// The names stand in so many columns, none over another one.
const COLUMNS: u16 = 14;

/// So many symbols of this kind, each of which draws as much as one can, in the rows from this one on.
fn many(kind: PointKind, count: u16, row: u16) -> impl Iterator<Item = Mark> {
    (0..count).map(move |place| {
        let across = f64::from(place % COLUMNS) * 62.0 - 405.0;
        let down = f64::from(place / COLUMNS + row) * 14.0 - 310.0;
        let map = map_of(Room::Whole);
        let view = Field::WHOLE.view(&map).unwrap();
        let ring = Field::WHOLE.ring.0;
        let at = pt(ring.x + across as f32, ring.y + down as f32);
        let [lat_deg, lon_deg] = view.projection.unproject(at);
        let mut mark = mark(&format!("W{place:06}"), kind, [0.0, 0.0]);
        mark.at = Spot::of(LatLon::new(lat_deg, lon_deg));
        mark.sign.has_services = true;
        mark.sign.is_towered = place.is_multiple_of(2);
        mark.sign.letter = place.is_multiple_of(3).then_some(Letter::Heliport);
        if kind == PointKind::Ndb {
            mark.sign.sends = Some(NavaidKind::Ndb);
        }
        mark
    })
}

/// An altitude with as much as one can have.
const CONSTRAINT: Constraint = Constraint {
    altitude: CrossingAltitude::Feet(88_888.0),
    bounds: [true; 2],
    kind: ConstraintKind::Own,
    is_barred: true,
};

fn map_of(room: Room) -> Map {
    Map {
        room,
        callouts: Callouts::All,
        orientation: Orientation::Heading,
        range: MapRange::FIRST.turned(-3),
        ..map()
    }
}

/// As many symbols of each kind as there can be.
fn symbols(stations: u16) -> impl Iterator<Item = Mark> {
    many(PointKind::Airport, 200, 0)
        .chain(many(PointKind::Vor, stations, 15))
        .chain(many(PointKind::Ndb, 80 - stations, 15))
        .chain(many(PointKind::Fix, 300, 21))
        .chain(many(PointKind::User, 60, 43))
}

/// Every list with as much in it as it holds.
fn full(stations: u16) -> Marks {
    let end = |course_deg, nm| mark("VORDMEX", PointKind::Vor, [course_deg, nm]);
    let leg = |place: u16| Airway {
        route: ShortName::of("UN12345"),
        is_high: place.is_multiple_of(2),
        ends: [
            end(f64::from(place) * 1.2, 60.0),
            end(f64::from(place) * 1.2 + 170.0, 60.0),
        ],
    };
    let mut marks = Marks::of(symbols(stations), (0..300).map(leg));
    marks.has_roses = true;
    assert!(!marks.is_cut());
    marks
}

/// A plan with as many legs and waypoints as there can be.
fn plan() -> Route {
    let there = |place: u16| off(f64::from(place) * 3.6, 7.0);
    let pieces = (0..200).map(|place| {
        let line = Line::Straight([there(place), there(place + 45)]);
        let along = match place % 3 {
            0 => Along::Course,
            1 => Along::Heading,
            _ => Along::Joining,
        };
        piece(line, along, Stands::Ahead)
    });
    let points = (0..100).map(|place| RoutePoint {
        at: there(place),
        name: called("WWWWW"),
        sign: Some(mark("X", PointKind::Ndb, [0.0, 0.0]).sign),
        is_overflown: false,
        is_active: place == 0,
        constraint: Some(CONSTRAINT),
    });
    let route = Route::of(pieces, points);
    assert!(!route.pieces.is_cut && !route.points.is_cut);
    route
}

/// All that has room is drawn, in scenes of which each is well within what one can hold, and nothing is said to be
/// missing.
///
/// [2: MAP-270 limit]
#[test]
fn everything_that_has_room_is_drawn() {
    for room in [Room::Whole, Room::Inset, Room::InsetAtRight, Room::Compass] {
        for stations in [80, 0] {
            let layers = Layers {
                route: plan(),
                marks: full(stations),
                on_flight: full(stations),
                ..Layers::NONE
            };
            let map = map_of(room);
            let scenes = scenes(&map, &layers);
            for scene in &scenes {
                validate_layers(scene).unwrap();
                let room = MAX_SCENE_BYTES - scene.len();
                assert!(room > MAX_SCENE_BYTES / 8, "{room} bytes are left");
            }
            let seen: Vec<_> = scenes.iter().flat_map(|one| scene(one)).collect();
            assert!(texts(&seen, AMBER).is_empty(), "{:?}", texts(&seen, AMBER));
            assert!(areas(&seen, WHITE).iter().any(|area| area.len() > 5));
            assert!(texts(&seen, CYAN).iter().any(|(word, _)| word == "88888"));
            if room != Room::Whole {
                continue;
            }
            // Of the symbols on the page every one is there, and the beacons of the plan.
            let words = every_word(&seen);
            let discs = seen
                .iter()
                .filter(|one| matches!(one.shape, Shape::Disc(_, 8.0)));
            assert_eq!(discs.count(), 200);
            let dots = seen.iter().filter(|one| {
                one.colour == PURPLE && matches!(one.shape, Shape::Disc(_, radius) if radius < 1.0)
            });
            assert_eq!(dots.count(), (180 - usize::from(stations)) * 26);
            assert_eq!(texts(&seen, MAGENTA).len(), 1);
            assert_eq!(words.iter().filter(|word| *word == "WWWWW").count(), 100);
        }
    }
}

/// Where no airway and no leg of the plan has its label, every symbol has its name.
///
/// [2: MAP-270 limit]
#[test]
fn every_symbol_has_its_name() {
    let layers = Layers {
        marks: Marks::of(symbols(80), []),
        ..Layers::NONE
    };
    let mut names = Vec::new();
    for one in scenes(&map_of(Room::Whole), &layers) {
        assert!(one.len() < MAX_SCENE_BYTES / 8 * 7);
        names.extend(every_word(&scene(&one)));
    }
    names.retain(|word| word.len() == 7 && word.starts_with('W'));
    assert_eq!(names.len(), 200 + 80 + 300 + 60);
}

/// Should the symbols be more than a scene can hold all the same, those of the others are there, and so is what does not
/// belong to them.
#[test]
fn a_scene_that_is_too_large_is_left_out_alone() {
    let (field, map) = (Field::WHOLE, map());
    let view: View = field.view(&map).unwrap();
    let long = (0..10_000_u16).map(|at| pt(f32::from(at % 800) + 152.0, 300.0));
    let sign = mark("X", PointKind::Vor, [0.0, 0.0]).sign;
    let symbol = |x| Thing::Symbol(pt(x, 200.0), &sign);
    let things = [
        symbol(300.0),
        Thing::Leg(long.collect(), 5.0, WHITE),
        symbol(400.0),
    ];
    let mut buffers = CanvasBuffers::new(Faces::load().unwrap());
    let mut scenes = Vec::new();
    assert!(!field.pack(&mut buffers, (&view, &map), &things, &[], &mut scenes));
    assert_eq!(scenes.len(), 2);
    scenes.clear();
    let small = [symbol(300.0), symbol(400.0)];
    assert!(field.pack(&mut buffers, (&view, &map), &small, &[], &mut scenes));
    assert_eq!(scenes.len(), 1);
}

/// Every sign that a waypoint can have.
fn signs() -> Vec<Sign> {
    let mut symbols = Vec::new();
    for kind in [
        PointKind::Airport,
        PointKind::Vor,
        PointKind::Ndb,
        PointKind::Fix,
        PointKind::VisualPoint,
        PointKind::User,
    ] {
        for sends in [
            None,
            Some(NavaidKind::Ndb),
            Some(NavaidKind::Vor),
            Some(NavaidKind::VorDme),
            Some(NavaidKind::Vortac),
            Some(NavaidKind::Tacan),
            Some(NavaidKind::Dme),
        ] {
            for letter in [None, Some(Letter::Heliport), Some(Letter::Restricted)] {
                for [is_soft, is_towered] in [[false; 2], [true, false], [false, true]] {
                    let mut sign = mark("X", kind, [0.0, 0.0]).sign;
                    (sign.sends, sign.letter) = (sends, letter);
                    (sign.is_soft, sign.is_towered) = (is_soft, is_towered);
                    sign.has_services = true;
                    symbols.push(sign);
                }
            }
        }
    }
    symbols
}

/// How much room a thing takes is told in advance, and never too low.
#[test]
fn no_thing_takes_more_room_than_it_says() {
    let (field, map) = (Field::WHOLE, map_of(Room::Whole));
    let view = field.view(&map).unwrap();
    let mut buffers = CanvasBuffers::new(Faces::load().unwrap());
    let mut sizes = |things: &[Thing<'_>]| {
        let mut scenes = Vec::new();
        assert!(field.pack(&mut buffers, (&view, &map), things, &[], &mut scenes));
        scenes.iter().map(Vec::len).sum::<usize>()
    };
    let at = field.ring.0;
    let station = mark("VOR", PointKind::Vor, [0.0, 0.0]);
    let symbols = signs();
    let chain = |corners: u16| {
        (0..corners)
            .map(|x| pt(f32::from(x) + 200.0, 300.0))
            .collect()
    };
    let beads = |many| vec![(at, 0.5); many];
    let plan = plan();
    let first = plan.points.iter().next().unwrap();
    let cases = [[false, false], [true, false], [false, true]];
    let end = |sign: &Sign| {
        cases.map(|[is_overflown, is_active]| RoutePoint {
            at: Spot::of(HERE),
            sign: Some(*sign),
            is_overflown,
            is_active,
            ..*first
        })
    };
    let mut ends: Vec<_> = symbols.iter().flat_map(end).collect();
    let far = LegName {
        along_nm: Some(-188),
        ..first.name
    };
    ends.push(RoutePoint {
        name: far,
        ..ends[0]
    });
    let mut things: Vec<_> = symbols.iter().map(|sign| Thing::Symbol(at, sign)).collect();
    things.extend([
        Thing::Leg(chain(2), 5.0, WHITE),
        Thing::Leg(chain(100), 5.0, WHITE),
        Thing::Arrows(beads(1), WHITE),
        Thing::Arrows(beads(100), WHITE),
        Thing::Squares(beads(1), WHITE),
        Thing::Squares(beads(100), WHITE),
        Thing::Plate(Rect::centred(at, 60.0, 14.0), "WWWWWWW"),
        Thing::Rose(&station),
        Thing::Name(at, "WWWWWWW"),
    ]);
    things.extend(ends.iter().map(Thing::End));
    let route = Route::of([], [ends[0]]);
    let mut canvas = CanvasBuffers::new(Faces::load().unwrap());
    let mut altitudes = Vec::new();
    let write = |canvas: &mut Canvas<'_>| altitudes = callouts(canvas, (&view, &map), &route, &[]);
    canvas.scene(write).unwrap();
    assert_eq!(altitudes.len(), 1);
    things.extend(altitudes.into_iter().map(Thing::Callout));
    let empty = sizes(&[Thing::Name(at, "")]);
    for thing in things {
        let (says, words) = (thing.bytes(), format!("{thing:?}"));
        let takes = sizes(&[thing]) - empty;
        assert!(takes > 0 && takes <= says, "{takes} of {says}: {words}");
    }
}
