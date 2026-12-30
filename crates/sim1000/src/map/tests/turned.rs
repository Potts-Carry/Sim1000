// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A map on which something else than north is up.

use sim1000_avionics::map::{Airway, ShortName};

use super::marks::mark;
use super::route::point;
use super::*;

/// Everything that has a name or a label: two waypoints of the plan with the leg between them, an airport, a station,
/// an intersection and an airway. They lie this far to the right of straight up on the map. Up to 7.5 miles an
/// intersection has its name.
fn all(up_deg: f64) -> Layers {
    let at = |beside_deg: f64, nm: f64| [up_deg + beside_deg, nm];
    let spot = |beside_deg, nm| {
        let [course_deg, nm] = at(beside_deg, nm);
        off(course_deg, nm)
    };
    let (from, to) = (spot(-60.0, 1.2), spot(10.0, 3.4));
    let line = piece(Line::Straight([from, to]), Along::Course, Stands::Active);
    let points = [point(from, called("FROM")), point(to, called("TO"))];
    let ends = [
        mark("ONE", PointKind::Fix, at(100.0, 3.8)),
        mark("OTHER", PointKind::Fix, at(150.0, 3.8)),
    ];
    let marks = [
        mark("KAAA", PointKind::Airport, at(60.0, 2.4)),
        mark("BBB", PointKind::Vor, at(200.0, 2.9)),
        mark("CROSS", PointKind::Fix, at(280.0, 3.8)),
    ];
    let route = ShortName::of("V99");
    let airway = Airway {
        route,
        is_high: false,
        ends,
    };
    Layers {
        route: Route::of([line], points),
        marks: Marks::of(marks, [airway]),
        ..Layers::NONE
    }
}

/// What turns with the map is where things lie. Every word is read from left to right, and its box stands to what it
/// names as on a map with north up.
///
/// [2: MAP-298]
#[test]
fn the_words_stand_upright_whichever_way_is_up() {
    let names = ["FROM", "TO", "KAAA", "BBB", "CROSS", "V99"];
    let at = |up_deg| {
        // Near the equator a mile is as long in every direction.
        let map = Map {
            up_deg,
            range: MapRange::FIRST.turned(-3),
            ..map()
        };
        let seen = shows(&map, &all(up_deg));
        names.map(|name| {
            let its = seen.iter().find_map(|one| match &one.shape {
                Shape::Text(word, at, ..) if word == name => Some(*at),
                _ => None,
            });
            its.unwrap_or_else(|| panic!("{name} is not there at {up_deg}"))
        })
    };
    let wanted = at(0.0);
    for up_deg in [45.0, 116.0, 200.0, 300.0] {
        for ((name, its), wanted) in names.iter().zip(at(up_deg)).zip(wanted) {
            let off = (its[0] - wanted[0]).hypot(its[1] - wanted[1]);
            assert!(off < 3.0, "{name} at {up_deg}: {its:?} and not {wanted:?}");
        }
    }
}

/// While the crew looks at the legs of the plan the map does not say which way is up, unless it is north.
///
/// [2: MAP-297]
#[test]
fn a_map_of_the_legs_does_not_say_which_way_is_up() {
    for room in [Room::Whole, Room::BesidePlan, Room::Inset] {
        for (orientation, label) in [
            (Orientation::North, "NORTH UP"),
            (Orientation::Track, "TRK UP"),
            (Orientation::Heading, "HDG UP"),
        ] {
            for is_reviewed in [false, true] {
                let map = Map {
                    room,
                    orientation,
                    is_reviewed,
                    ..map()
                };
                let words = every_word(&alone(&map));
                let is_there = !is_reviewed || orientation == Orientation::North;
                for word in [label, "N"] {
                    let has = words.iter().any(|one| one == word);
                    assert_eq!(has, is_there, "{room:?} {label} {is_reviewed}");
                }
            }
        }
    }
}

/// Every symbol name carries a dark rim so the range ring breaks cleanly behind its letters.
#[test]
fn a_symbol_name_has_a_dark_rim() {
    let map = Map {
        range: MapRange::FIRST.turned(-3),
        ..map()
    };
    let layers = Layers {
        marks: Marks::of([mark("DMRG", PointKind::Airport, [0.0, 2.0])], []),
        ..Layers::NONE
    };
    let seen = shows(&map, &layers);
    let has_rim = seen.iter().any(|one| {
        one.face.is_some_and(sim_glass::is_rim)
            && one.colour == BLACK
            && matches!(&one.shape, Shape::Text(word, ..) if word == "DMRG")
    });
    assert!(has_rim, "expected a black rim beneath DMRG");
}

/// On the inset map a route waypoint near the upper-left corner moves its label clear of the north arrow.
#[test]
fn a_route_label_clears_the_north_arrow_on_the_inset_map() {
    let field = Field::INSET;
    let map = Map {
        room: Room::Inset,
        orientation: Orientation::Track,
        up_deg: 116.0,
        range: MapRange::FIRST,
        ..map()
    };
    let view = field.view(&map).unwrap();
    let [nx, ny, size] = field.north;
    let arrow = pt(field.window.x + nx, field.window.y + ny);
    let [lat_deg, lon_deg] = view.projection.unproject(arrow);
    let at = Spot::of(LatLon::new(lat_deg, lon_deg));
    let route = Route::of([], [point(at, called("DMVY"))]);
    let seen = of(&map, route);
    let label_at = seen
        .iter()
        .find_map(|one| match &one.shape {
            Shape::Text(word, pos, ..) if word == "DMVY" => Some(*pos),
            _ => None,
        })
        .expect("DMVY label must stay visible");
    let reach = 21.0 * size;
    let hits_arrow = (label_at[0] - arrow.x).abs() < reach && (label_at[1] - arrow.y).abs() < reach;
    assert!(
        !hits_arrow,
        "DMVY label at {label_at:?} overlaps north arrow at {arrow:?}"
    );
}
