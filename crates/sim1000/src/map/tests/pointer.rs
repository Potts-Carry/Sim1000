// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The pointer of the crew, what it points at, and the box that tells of the place.

use avionics_base::readings::Bearing;
use sim1000_avionics::map::{Mark, Pointed, Vectors, WindArrow};
use sim1000_avionics::navigation_status::Ahead;
use sim1000_avionics::setup::{North, PositionFormat};

use super::*;

const PALE: Rgba8 = Rgba8::rgb(200, 204, 200);
/// The middle of the map lies 20 miles to the north of the aircraft, and the pointer ten to the east of that.
const EAST_NM: f64 = 10.0;

/// Every map on which there can be one.
const ROOMS: [Room; 5] = [
    Room::Whole,
    Room::BesideColumn,
    Room::BesidePlan,
    Room::Inset,
    Room::InsetAtRight,
];

fn pointed() -> Pointed {
    let middle = HERE.moved(0.0, 20.0);
    Pointed {
        middle,
        at: middle.moved(90.0, EAST_NM),
        way: Placed::Measured(Ahead {
            distance_nm: Some(22.4),
            bearing: Some(Bearing(26.4)),
        }),
        north: North::Magnetic,
        format: PositionFormat::Minutes,
        under: None,
        measures: false,
        from: None,
        elev_ft: None,
        is_dark: false,
    }
}

fn with_pointer(room: Room, pointer: Pointed) -> Map {
    Map {
        room,
        pointer: Some(pointer),
        ..map()
    }
}

/// Where the place of the pointer is on a map in this field.
fn tip(field: &Field) -> [f32; 2] {
    let (middle, ring) = field.ring;
    [middle.x + ring * EAST_NM as f32 / 25.0, middle.y]
}

/// The arrows: white areas of seven corners.
fn arrows(seen: &[Seen]) -> Vec<Vec<[f32; 2]>> {
    let mut its = areas(seen, WHITE);
    its.retain(|corners| corners.len() == 7);
    its
}

/// The logic counts the pixels of the maps, and here they are drawn.
///
/// [2: MAP-304]
#[test]
fn the_pointer_knows_how_large_the_maps_are() {
    for room in ROOMS {
        let extent = room.extent().unwrap();
        let Field { window, ring, .. } = Field::of(room);
        let (middle, radius) = ring;
        assert_eq!(extent.ring, f64::from(radius));
        let across = [middle.x - window.x, window.right() - middle.x];
        let along = [window.bottom() - middle.y, middle.y - window.y];
        assert_eq!(extent.across, across.map(f64::from), "{room:?}");
        assert_eq!(extent.along, along.map(f64::from), "{room:?}");
    }
    assert_eq!(Room::Compass.extent(), None);
}

/// A white arrow with a black rim, whose point is at the place and at the upper left of it. It is dark for a half of the
/// time.
///
/// [2: MAP-204]
#[test]
fn the_pointer_is_an_arrow_with_its_point_at_the_place() {
    for room in ROOMS {
        let seen = alone(&with_pointer(room, pointed()));
        let its = arrows(&seen);
        assert_eq!(its.len(), 1, "{room:?}");
        let corners = &its[0];
        assert_at(corners[0], tip(&Field::of(room)));
        let far = |axis: usize| corners.iter().map(move |at| at[axis] - corners[0][axis]);
        assert!(far(0).chain(far(1)).all(|far| far >= 0.0));
        let long = corners
            .iter()
            .map(|at| (at[0] - corners[0][0]).hypot(at[1] - corners[0][1]));
        let long = long.fold(0.0, f32::max);
        assert!((20.0..26.0).contains(&long), "{long}");
        let rims = chains(&seen, BLACK, 3.0);
        assert!(rims.iter().any(|rim| rim[0] == corners[0]));
        let dark = Pointed {
            is_dark: true,
            ..pointed()
        };
        assert!(arrows(&alone(&with_pointer(room, dark))).is_empty());
    }
}

/// The same arrow has a black box below it with two words in it while the crew measures.
///
/// [2: MAP-205]
#[test]
fn the_pointer_that_measures_has_two_words_below_it() {
    for room in ROOMS {
        let measures = Pointed {
            measures: true,
            ..pointed()
        };
        let seen = alone(&with_pointer(room, measures));
        assert_eq!(
            arrows(&seen),
            arrows(&alone(&with_pointer(room, pointed())))
        );
        let words = texts(&seen, WHITE);
        let at = |word: &str| words.iter().find(|(text, _)| text == word).unwrap().1;
        let (upper, lower) = (at("SEL"), at("REF"));
        let tip = tip(&Field::of(room));
        assert!(tip[1] < upper[1] && upper[1] < lower[1]);
        let grounds = areas(&seen, BLACK);
        let holds = |corners: &Vec<[f32; 2]>, at: [f32; 2]| {
            let within = |axis: usize| {
                let along = || corners.iter().map(move |corner| corner[axis]);
                along().fold(f32::MAX, f32::min) < at[axis]
                    && at[axis] < along().fold(f32::MIN, f32::max)
            };
            within(0) && within(1)
        };
        assert!(
            grounds
                .iter()
                .any(|ground| holds(ground, upper) && holds(ground, lower))
        );
        let words = texts(&alone(&with_pointer(room, pointed())), WHITE);
        assert!(words.iter().all(|(text, _)| text != "SEL" && text != "REF"));
    }
}

/// White dashes lead from where the crew measures to the pointer.
///
/// [2: MAP-109]
#[test]
fn a_dashed_line_leads_to_the_pointer() {
    for room in ROOMS {
        let from = pointed().middle.moved(270.0, 5.0);
        let measures = Pointed {
            measures: true,
            from: Some(from),
            ..pointed()
        };
        let seen = alone(&with_pointer(room, measures));
        let dashes = chains(&seen, WHITE, 2.2);
        let field = Field::of(room);
        let (middle, ring) = field.ring;
        let ends = [middle.x - ring * 5.0 / 25.0, tip(&field)[0]];
        let gone = |dash: &Vec<[f32; 2]>| (dash[1][0] - dash[0][0]).abs();
        let long: f32 = dashes.iter().map(gone).sum();
        let part = long / (ends[1] - ends[0]);
        assert!((0.4..0.65).contains(&part), "{room:?} {part}");
        for dash in &dashes {
            assert!(
                dash.iter().all(|at| (at[1] - middle.y).abs() < 0.5),
                "{dash:?}"
            );
            let is_between = |at: &[f32; 2]| (ends[0] - 4.0..=ends[1] + 4.0).contains(&at[0]);
            assert!(dash.iter().all(is_between), "{dash:?}");
        }
        let lost = Pointed {
            from: None,
            ..measures
        };
        assert_eq!(
            chains(&alone(&with_pointer(room, lost)), WHITE, 2.2).len(),
            0
        );
    }
}

/// Along the upper edge a box tells how far the place is, in which direction and where, and has dashes for the height of
/// the ground.
///
/// [2: MAP-303] [2: MAP-303 invalid]
#[test]
fn a_box_tells_of_the_place() {
    for room in ROOMS {
        let words = |pointer| {
            let seen = alone(&with_pointer(room, pointer));
            let labels = texts(&seen, WHITE);
            for name in ["DIS", "BRG", "ELEV"] {
                let (_, at) = labels.iter().find(|(text, _)| text == name).unwrap();
                let window = Field::of(room).window;
                assert!(window.contains(pt(at[0], at[1])));
                assert!(at[1] - window.y < 30.0, "{name} {at:?}");
            }
            let its = texts(&seen, CYAN).into_iter().map(|(text, _)| text);
            its.collect::<Vec<_>>()
        };
        let has = |words: &[String], wanted: &str| words.iter().any(|word| word == wanted);
        let there = words(pointed());
        for wanted in ["22.4", "NM", "026°", "_____", "FT", "N", "W"] {
            assert!(has(&there, wanted), "{room:?} {wanted} {there:?}");
        }
        assert!(
            there.iter().any(|word| word.contains("39°19.97'")),
            "{there:?}"
        );
        let lost = words(Pointed {
            way: Placed::Measured(Ahead::default()),
            north: North::True,
            ..pointed()
        });
        for wanted in ["__._", "___°", "T"] {
            assert!(has(&lost, wanted), "{room:?} {wanted} {lost:?}");
        }
        assert!(
            !has(&lost, "22.4") && !has(&lost, "026°"),
            "{room:?} {lost:?}"
        );
        let with_elev = words(Pointed {
            elev_ft: Some(1254.6),
            ..pointed()
        });
        assert!(has(&with_elev, "1255"), "{room:?} {with_elev:?}");
        assert!(!has(&with_elev, "_____"), "{room:?} {with_elev:?}");
    }
}

/// The waypoint at which it points stands out: with its name, also if the map has left that out, on a dark plate. It is
/// not drawn a second time.
///
/// [2: MAP-306]
#[test]
fn what_it_points_at_stands_out() {
    for room in ROOMS {
        let at = Spot::of(pointed().at);
        let one = super::subject::mark("CROSS", PointKind::Fix, at);
        let other = super::subject::mark(
            "BESIDE",
            PointKind::Fix,
            Spot::of(pointed().at.moved(90.0, 1.0)),
        );
        // Over ten miles the map leaves the names of the intersections out.
        let layers = Layers {
            marks: Marks::of([one, other], []),
            ..Layers::NONE
        };
        let shown = |under: Option<Mark>| {
            let map = with_pointer(room, Pointed { under, ..pointed() });
            shows(
                &Map {
                    range: MapRange::FIRST,
                    ..map
                },
                &layers,
            )
        };
        let names = |seen: &[Seen], name: &str| {
            every_word(seen).iter().filter(|word| *word == name).count()
        };
        let plain = shown(None);
        let high = shown(Some(one));
        assert_eq!((names(&plain, "CROSS"), names(&high, "CROSS")), (0, 1));
        assert_eq!(names(&high, "BESIDE"), 0);
        let rings = |seen: &[Seen]| {
            let its = seen.iter().filter(|one| one.colour == PALE);
            its.filter(|one| matches!(one.shape, Shape::Arc(_, 13.0, _)))
                .count()
        };
        assert_eq!((rings(&plain), rings(&high)), (0, 1));
    }
}

/// While the map is not about the aircraft any more that is where it is, and a cross marks the middle.
///
/// [2: MAP-306]
#[test]
fn the_aircraft_stands_where_it_is() {
    for room in ROOMS {
        let seen = alone(&with_pointer(room, pointed()));
        let (middle, ring) = Field::of(room).ring;
        let bodies = areas(&seen, WHITE);
        let body = bodies.iter().find(|body| body.len() > 7).unwrap();
        let mean = |axis: usize| body.iter().map(|at| at[axis]).sum::<f32>() / body.len() as f32;
        // Twenty miles below the middle.
        assert!((mean(0) - middle.x).abs() < 3.0, "{room:?}");
        assert!(
            (mean(1) - middle.y - ring * 20.0 / 25.0).abs() < 12.0,
            "{room:?}"
        );
        let crosses = |seen: &[Seen]| chains(seen, Rgba8::rgb(190, 194, 197), 1.5).len();
        assert_eq!(
            (crosses(&seen), crosses(&alone(&Map { room, ..map() }))),
            (2, 0)
        );
    }
}

/// With north up the arrow to it stays, and otherwise neither that nor the wind is there. In no case are there words that
/// say which way is up.
///
/// [2: MAP-073] [2: MAP-306]
#[test]
fn neither_the_top_nor_the_wind_is_told_unless_north_is_up() {
    let wind = WindArrow {
        to_deg: 90.0,
        speed_kt: 22.0,
    };
    for room in ROOMS {
        for (orientation, label) in [
            (Orientation::North, "NORTH UP"),
            (Orientation::Track, "TRK UP"),
            (Orientation::Heading, "HDG UP"),
        ] {
            let of = |pointer| {
                let map = Map {
                    room,
                    orientation,
                    pointer,
                    vectors: Vectors {
                        wind: Some(wind),
                        ..Vectors::default()
                    },
                    ..map()
                };
                let words = every_word(&alone(&map));
                // The box tells how far to the north and to the west the place is.
                let count = |wanted: &str| words.iter().filter(|word| *word == wanted).count();
                let norths = count("N") - usize::from(pointer.is_some());
                [count(label), norths, count("22")]
            };
            assert_eq!(of(None), [1; 3], "{room:?}");
            let left = usize::from(orientation == Orientation::North);
            assert_eq!(of(Some(pointed())), [0, left, left], "{room:?} {label}");
        }
    }
}
