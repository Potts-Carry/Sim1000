// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The maps of the flight display.

use indicate_instrument_scene::HAlign;
use sim1000_avionics::flight_display::FlightDisplay;
use sim1000_avionics::map::{Airway, ShortName};

use super::marks::TEAL;
use super::subject::{mark, plain};
use super::*;
use crate::FlightFace;
use crate::colours::{AMBER, CARD};

const MIDDLE: [f32; 2] = [460.0, 640.5];
const RIM: f32 = 174.5;

fn on(room: Room) -> Map {
    Map {
        room,
        orientation: Orientation::Heading,
        ..map()
    }
}

/// What is on the map with this plan and these marks around the flight display, and others around the pages.
fn told(map: &Map, route: Route, marks: Marks) -> Vec<Seen> {
    let layers = Layers {
        route,
        marks: Marks::of([mark("PAGES", PointKind::Vor, off(90.0, 5.0))], []),
        on_flight: marks,
        ..Layers::NONE
    };
    shows(map, &layers)
}

fn bare(map: &Map) -> Vec<Seen> {
    told(map, Route::of([], []), Marks::of([], []))
}

/// The active leg from the aircraft to this place, and a waypoint there.
fn leg_to(to: Spot) -> Route {
    let line = Line::Straight([Spot::of(HERE), to]);
    let sign = plain(PointKind::Fix);
    let point = RoutePoint {
        at: to,
        waypoint: Some((Ident::new("GOAL").unwrap(), sign)),
        is_overflown: false,
        is_active: true,
    };
    Route::of([piece(line, Along::Course, Stands::Active)], [point])
}

fn every_word(seen: &[Seen]) -> Vec<String> {
    let words = seen.iter().filter_map(|one| match &one.shape {
        Shape::Text(word, ..) => Some(word.clone()),
        _ => None,
    });
    words.collect()
}

fn far(from: [f32; 2], [x, y]: [f32; 2]) -> f32 {
    (x - from[0]).hypot(y - from[1])
}

/// How many edges are drawn round this window.
fn edges(seen: &[Seen], window: Rect) -> usize {
    let corners = [[window.x, window.y], [window.right(), window.bottom()]];
    let its = seen.iter().filter(|one| match &one.shape {
        Shape::Line(points, 1.0) => corners.iter().all(|corner| points.contains(corner)),
        _ => false,
    });
    its.count()
}

/// Its boxes stand at its upper left, that with the range below that with the direction.
///
/// [2: MAP-019]
#[test]
fn the_inset_has_its_ring_and_its_boxes() {
    for (room, left, top, ring) in [
        (Room::Inset, 0.0, 483.75, [120.0, 596.75]),
        (Room::InsetAtRight, 717.0, 490.0, [870.0, 601.0]),
    ] {
        let seen = bare(&on(room));
        assert!(seen.iter().any(|one| {
            one.colour == WHITE && one.shape == Shape::Arc(ring, 91.0, [0.0, 360.0])
        }));
        assert_eq!(edges(&seen, Field::of(room).window), 1);
        let words = texts(&seen, CYAN);
        let its = |word: &str| words.iter().find(|(text, _)| text == word).unwrap().1;
        for (word, below) in [("HDG UP", 9.5), ("25", 34.5), ("NM", 34.5)] {
            let [x, y] = its(word);
            assert!((left..left + 87.0).contains(&x), "{word} {x}");
            assert!((y - top - below).abs() < 3.0, "{word} {y}");
        }
        // The range is the ring here too.
        let seen = told(&on(room), leg_to(off(0.0, 25.0)), Marks::of([], []));
        let way = &chains(&seen, MAGENTA, 5.0)[0];
        assert_at(way[0], ring);
        assert!((far(ring, way[way.len() - 1]) - 91.0).abs() < 2.0);
    }
}

/// It goes with its own range, and not with that of the pages.
#[test]
fn the_flight_display_has_its_own_symbols() {
    for room in [Room::Inset, Room::InsetAtRight, Room::Compass] {
        let marks = Marks::of([mark("OWN", PointKind::Vor, off(20.0, 8.0))], []);
        let seen = told(&on(room), Route::of([], []), marks);
        let words = every_word(&seen);
        assert!(words.contains(&"OWN".to_owned()), "{words:?}");
        assert!(!words.contains(&"PAGES".to_owned()));
    }
}

/// The aircraft stands a little below the middle of the card, and the range is as far from it as the rim from the
/// middle. Nothing goes over the rim.
///
/// [2: MAP-004] [2: MAP-282 normal] [2: MAP-282 limit]
#[test]
fn the_map_fills_the_card_of_the_compass() {
    for course in [0.0, 70.0, 135.0, 250.0] {
        let map = Map {
            up_deg: 30.0,
            ..on(Room::Compass)
        };
        let place = off(course, 400.0);
        let marks = |nm| Marks::of([mark("NEAR", PointKind::Vor, off(course, nm))], []);
        let seen = told(&map, leg_to(place), marks(8.0));
        assert!(
            seen.iter()
                .any(|one| one.colour == CARD && one.shape == Shape::Disc(MIDDLE, RIM))
        );
        let way = &chains(&seen, MAGENTA, 5.0)[0];
        assert_at(way[0], [460.0, 652.5]);
        assert!((far(MIDDLE, way[way.len() - 1]) - RIM).abs() < 0.1);
        // The waypoint is behind it, and its label with it.
        assert!(texts(&seen, MAGENTA).is_empty());
        let words = every_word(&seen);
        assert!(words.contains(&"NEAR".to_owned()));
        // The names of what is near the rim, and the signs that would go over it, are not there. An airway and the
        // rose of a station are cut.
        for nm in [20.0, 23.0, 24.0, 26.0] {
            let to = |course_deg| mark("TO", PointKind::Vor, off(course_deg, 60.0));
            let airway = Airway {
                route: ShortName::of("V4"),
                is_high: false,
                ends: [to(course - 100.0), to(course + 100.0)],
            };
            let its = mark("NEAR", PointKind::Vor, off(course, nm));
            for one in told(&map, leg_to(place), Marks::of([its], [airway])) {
                let corners = |points: &[[f32; 2]]| {
                    let all = points.iter().map(|at| far(MIDDLE, *at));
                    all.fold(0.0, f32::max)
                };
                let reach = match &one.shape {
                    Shape::Line(points, _) | Shape::Area(points) => corners(points),
                    Shape::Arc(at, radius, _) | Shape::Disc(at, radius) => {
                        far(MIDDLE, *at) + radius
                    }
                    Shape::Text(_, at, ..) => far(MIDDLE, *at) + 5.0,
                };
                assert!(reach < RIM + 0.1, "{nm} {one:?}");
            }
        }
    }
    let seen = told(
        &on(Room::Compass),
        leg_to(off(0.0, 25.0)),
        Marks::of([], []),
    );
    let way = &chains(&seen, MAGENTA, 5.0)[0];
    assert!((652.5 - way[way.len() - 1][1] - RIM).abs() < 4.0);
}

/// The marks along a leg and the rose of a station end there too, and the card has no edge but its rim.
///
/// [2: MAP-282 limit]
#[test]
fn what_lies_along_a_line_ends_at_the_rim() {
    let map = Map {
        range: MapRange::FIRST.turned(-3),
        ..on(Room::Compass)
    };
    for course in [0.0, 70.0, 135.0, 250.0] {
        let line = Line::Straight([Spot::of(HERE), off(course, 400.0)]);
        let pieces = [
            piece(line, Along::Heading, Stands::Active),
            piece(line, Along::Joining, Stands::Ahead),
        ];
        let mut marks = Marks::of([mark("NEAR", PointKind::Vor, off(course, 6.5))], []);
        marks.has_roses = true;
        let seen = told(&map, Route::of(pieces, []), marks);
        for colour in [MAGENTA, WHITE] {
            let areas = areas(&seen, colour);
            assert!(areas.len() > 3, "{course}: {areas:?}");
            let mut corners = areas.iter().flatten();
            assert!(corners.all(|at| far(MIDDLE, *at) < RIM), "{course}");
        }
        let rose: Vec<_> = seen.iter().filter(|one| one.colour == TEAL).collect();
        assert!(rose.len() > 5, "{course}: {rose:?}");
        assert!(rose.iter().all(|one| match &one.shape {
            Shape::Line(points, _) => points.iter().all(|at| far(MIDDLE, *at) < RIM + 0.1),
            _ => false,
        }));
        assert_eq!(edges(&seen, Field::of(Room::Compass).window), 0);
    }
}

/// The card cannot be turned to a map that has the north up, so there is none. The aircraft has no nose then.
///
/// [2: MAP-280 invalid] [2: MAP-206 invalid]
#[test]
fn without_a_heading_the_card_has_no_map() {
    let lost = Map {
        orientation: Orientation::North,
        nose_deg: None,
        ..on(Room::Compass)
    };
    let marks = || Marks::of([mark("NEAR", PointKind::Vor, off(0.0, 8.0))], []);
    let seen = told(&lost, leg_to(off(40.0, 9.0)), marks());
    assert_eq!(every_word(&seen), ["25", "NM"]);
    assert!(chains(&seen, MAGENTA, 5.0).is_empty());
    let discs = seen.iter().filter(|one| {
        matches!(one.shape, Shape::Disc([x, y], radius) if (x, y) == (460.0, 652.5) && radius < 20.0)
    });
    assert_eq!(discs.count(), 4);
    // The inset has its own ring, and turns to the north.
    let seen = told(
        &Map {
            room: Room::Inset,
            ..lost
        },
        leg_to(off(40.0, 9.0)),
        marks(),
    );
    assert!(every_word(&seen).contains(&"NEAR".to_owned()));
}

/// Neither an aircraft nor anything else is there without a place, and one that is reckoned says so.
///
/// [2: MAP-207, MAP-223]
#[test]
fn a_place_that_is_reckoned_or_not_known_is_told() {
    for room in [Room::Inset, Room::InsetAtRight, Room::Compass] {
        let reckoned = Map {
            at: Placed::Reckoned(Some(HERE)),
            ..on(room)
        };
        let seen = bare(&reckoned);
        let (ring, _) = Field::of(room).ring;
        let signs = texts(&seen, AMBER);
        let [(word, [x, y])] = &signs[..] else {
            panic!("{signs:?}")
        };
        assert_eq!((word.as_str(), *y), ("DR", ring.y));
        // It begins half its width to the left of the middle.
        assert!((ring.x - 20.0..ring.x - 8.0).contains(x), "{x}");
        let nowhere = Map {
            at: Placed::Measured(None),
            ..on(room)
        };
        let marks = Marks::of([mark("NEAR", PointKind::Vor, off(0.0, 8.0))], []);
        let seen = told(&nowhere, leg_to(off(40.0, 9.0)), marks);
        assert_eq!(every_word(&seen), ["NO GPS POSITION"]);
        assert!(areas(&seen, WHITE).is_empty());
        assert_eq!(Field::of(room).ground(&nowhere), None);
    }
}

/// What is missing is told in the room that there is.
#[test]
fn what_is_missing_is_told_within_the_edges() {
    let mut route = Route::of([], []);
    route.pieces.is_cut = true;
    for room in [Room::Inset, Room::InsetAtRight, Room::Compass] {
        let seen = told(&on(room), route, Marks::of([], []));
        let notes = texts(&seen, AMBER);
        assert_eq!(notes.len(), 1, "{notes:?}");
        let window = Field::of(room).window;
        let mut told = 0;
        let mut buffers = sim_glass::CanvasBuffers::new(sim_glass::Faces::load().unwrap());
        for one in &seen {
            let Shape::Text(word, [x, y], size, HAlign::Left) = &one.shape else {
                continue;
            };
            if one.colour != AMBER {
                continue;
            }
            let style = Text::new(FaceId::Regular, *size, WHITE);
            let mut wide = 0.0;
            buffers
                .scene(|canvas| wide = canvas.width(style, word))
                .unwrap();
            told += 1;
            for x in [*x, x + wide] {
                assert!(window.contains(pt(x, *y)), "{word} {x} {wide}");
            }
        }
        assert_eq!(told, 1);
    }
    // A page has room for it in the size of the other words.
    let layers = Layers {
        route,
        ..Layers::NONE
    };
    let page = shows(&map(), &layers);
    let mut notes = page.iter().filter(|one| one.colour == AMBER);
    assert!(notes.all(|one| matches!(one.shape, Shape::Text(_, _, 11.0, _))));
}

/// The time that runs in the corner in reversion is written below the words for what is missing, and not across them.
///
/// [2: MAP-284 limit]
#[test]
fn the_time_in_the_corner_leaves_the_words_free() {
    let mut route = Route::of([], []);
    route.pieces.is_cut = true;
    let its = (0..301).map(|_| mark("F", PointKind::Fix, off(0.0, 5.0)));
    let layers = Layers {
        route,
        on_flight: Marks::of(its, []),
        ..Layers::NONE
    };
    let mut shown = FlightDisplay::default();
    shown.over_ground.map = Some(on(Room::InsetAtRight));
    let frame = FlightFace::new().unwrap().frame(&shown, &layers).unwrap();
    let [_, over] = &frame.sheets;
    let seen: Vec<_> = over
        .scenes
        .iter()
        .flat_map(|slot| scene(&slot.scene))
        .collect();
    let time = texts(&seen, WHITE);
    let time = time.iter().find(|(word, _)| word == "TMR").unwrap().1;
    let notes = texts(&seen, AMBER);
    let words: Vec<_> = notes.iter().map(|(word, _)| word.as_str()).collect();
    assert_eq!(
        words,
        ["FLIGHT PLAN NOT SHOWN TO ITS END", "NOT ALL SYMBOLS SHOWN"]
    );
    for (word, at) in notes {
        assert!(time[1] - at[1] > 14.0, "{word} {at:?} {time:?}");
    }
}

/// The map in the compass has no intersection, also where one ends the leg of an airway. A station there is shown, and on
/// an inset both are.
///
/// [2: MAP-189]
#[test]
fn an_airway_brings_no_intersection_into_the_compass() {
    let airway = Airway {
        route: ShortName::of("V4"),
        is_high: false,
        ends: [
            mark("CROSS", PointKind::Fix, off(90.0, 8.0)),
            mark("VVV", PointKind::Vor, off(270.0, 8.0)),
        ],
    };
    for (room, is_there) in [(Room::Compass, false), (Room::Inset, true)] {
        let near = Map {
            range: MapRange::FIRST.turned(-1),
            ..on(room)
        };
        let seen = told(&near, Route::of([], []), Marks::of([], [airway]));
        let fixes = areas(&seen, CYAN).into_iter();
        let fixes = fixes.filter(|area| area.len() == 3).count();
        assert_eq!(fixes, usize::from(is_there), "{room:?}");
        assert!(every_word(&seen).contains(&"VVV".to_owned()));
        assert!(!every_word(&seen).contains(&"CROSS".to_owned()));
    }
}

/// The ground of an inset lies where its map does, with a name of its own. That of the pages goes on beside it.
#[test]
fn an_inset_asks_for_its_ground_and_the_card_for_none() {
    for room in [Room::Inset, Room::InsetAtRight] {
        let view = Field::of(room).ground(&on(room)).unwrap();
        let page = Field::WHOLE.ground(&map()).unwrap();
        assert_eq!(view.rect, Field::of(room).window);
        assert_ne!(view.id, page.id);
        let MapContent::TopDown(TopDownView { projection, .. }) = view.content else {
            panic!("{view:?}")
        };
        let Point { x, y } = projection.project(HERE.lat_deg, HERE.lon_deg);
        let (ring, _) = Field::of(room).ring;
        assert_at([x, y], [ring.x, ring.y]);
    }
    let compass = on(Room::Compass);
    assert_eq!(Field::of(Room::Compass).ground(&compass), None);
}
