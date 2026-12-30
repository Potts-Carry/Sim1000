// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A map of Mercator grows with the latitude: what that makes of the ring, and what there is near a pole.

use avionics_base::earth::wrap_180;
use sim1000_avionics::map::{Mark, Subject};

use super::marks::mark;
use super::*;

const MOST: MapRange = MapRange::LARGEST;

fn about(lat_deg: f64, range: MapRange) -> Map {
    Map {
        at: Placed::Measured(Some(LatLon::new(lat_deg, -95.0))),
        range,
        ..map()
    }
}

/// Where on the screen a place so far from the middle of this map is, beside that middle and in radii of the ring.
fn beside(map: &Map, course_deg: f64, nm: f64) -> Option<[f32; 2]> {
    let field = Field::of(map.room);
    let (ring, radius) = field.ring;
    let there = map.middle().unwrap().moved(course_deg, nm);
    let at = field.view(map).unwrap().of(there)?;
    Some([(at.x - ring.x) / radius, (at.y - ring.y) / radius])
}

/// How far that is.
fn far(map: &Map, course_deg: f64, nm: f64) -> f32 {
    let [x, y] = beside(map, course_deg, nm).unwrap();
    x.hypot(y)
}

/// The ring is the range in the middle of the map: a place that is a hundredth of it away stands at a hundredth of the
/// radius. Farther away the scale is that of the place, as on the ground beneath.
///
/// [2: MAP-289 normal] [2: MAP-289 limit]
#[test]
fn the_ring_is_the_range_at_the_scale_of_the_middle() {
    for lat_deg in [0.0, 39.0, 60.0, -60.0, 75.0, 84.0] {
        for range in (-17..=10).map(|clicks| MapRange::FIRST.turned(clicks)) {
            let map = about(lat_deg, range);
            let nm = range.metres() / 1_852.0;
            for course in [0.0, 90.0, 180.0, 270.0] {
                let near = far(&map, course, nm / 100.0) * 100.0;
                assert!((near - 1.0).abs() < 0.02, "{lat_deg} {range:?} {near}");
            }
        }
    }
    // At the greatest range, to the north, to the east and to the south.
    for (lat_deg, wanted) in [
        (0.0, [1.01, 1.00, 1.01]),
        (39.0, [1.16, 0.99, 0.91]),
        (60.0, [1.43, 0.95, 0.82]),
    ] {
        let map = about(lat_deg, MOST);
        for (course, wanted) in [0.0, 90.0, 180.0].into_iter().zip(wanted) {
            let is = far(&map, course, 1_000.0);
            assert!((is - wanted).abs() < 0.02, "{lat_deg} {course} {is}");
        }
    }
}

/// What lies to the north of the aircraft stands above it, and so on all round, up to the edge of the maps. Beyond that
/// nothing stands anywhere.
///
/// [2: MAP-289 limit]
#[test]
fn no_place_stands_on_the_wrong_side() {
    let both =
        [Room::Whole, Room::Compass].map(|room| [80.0, 84.9, -80.0, -84.9].map(|lat| (room, lat)));
    for (room, lat_deg) in both.concat() {
        for range in [MapRange::FIRST, MOST] {
            let map = Map {
                room,
                ..about(lat_deg, range)
            };
            let nm = range.metres() / 1_852.0;
            let mut seen = 0;
            for course in (0..360).step_by(5).map(f64::from) {
                for part in [0.3, 0.6, 1.0, 2.0] {
                    let middle = map.middle().unwrap();
                    let there = middle.moved(course, nm * part);
                    let place = beside(&map, course, nm * part);
                    assert_eq!(place.is_some(), there.lat_deg.abs() <= 85.0);
                    let Some([x, y]) = place else { continue };
                    let east = wrap_180(there.lon_deg - middle.lon_deg);
                    let north = there.lat_deg - middle.lat_deg;
                    // Of a place right behind the pole either side is the right one.
                    let is_aside = (0.01..179.99).contains(&east.abs());
                    assert!(!is_aside || (x > 0.0) == (east > 0.0), "{course}");
                    assert!(north.abs() < 0.01 || (y < 0.0) == (north > 0.0), "{course}");
                    assert!(x.hypot(y) > 0.05, "{lat_deg} {range:?} {course} {part}");
                    seen += 1;
                }
            }
            assert!(seen > 20, "{lat_deg} {range:?} {seen}");
        }
    }
}

/// Nearer to a pole there are words in the place of the map, on every one, and neither an aircraft nor a ring.
///
/// [2: MAP-289 invalid]
#[test]
fn near_a_pole_the_map_says_that_there_is_none() {
    let marks = Marks::of([mark("NEAR", PointKind::Vor, [0.0, 5.0])], []);
    for room in [Room::Whole, Room::Inset, Room::InsetAtRight, Room::Compass] {
        for lat_deg in [85.1, 90.0, -85.1, -90.0] {
            let map = Map {
                room,
                orientation: Orientation::Heading,
                ..about(lat_deg, MapRange::FIRST)
            };
            let layers = Layers {
                marks,
                on_flight: marks,
                ..Layers::NONE
            };
            let seen = shows(&map, &layers);
            assert_eq!(every_word(&seen), ["NO MAP NEAR THE POLES"], "{room:?}");
            assert!(areas(&seen, WHITE).is_empty());
            assert_eq!(Field::of(room).ground(&map), None);
        }
    }
}

/// The plan, the aircraft and the waypoint of a page are left out where they are beyond the edge, and a line is parted
/// there.
///
/// [2: MAP-289 limit]
#[test]
fn what_lies_beyond_the_edge_is_left_out() {
    let at = |lat_deg, lon_deg| Spot::of(LatLon::new(lat_deg, lon_deg));
    let over_the_pole = Line::Straight([at(84.0, -95.0), at(84.0, 85.0)]);
    let route = Route::of(
        [piece(over_the_pole, Along::Course, Stands::Active)],
        [("BEFORE", 84.4), ("BEYOND", 86.0)].map(|(name, lat_deg)| RoutePoint {
            at: at(lat_deg, -95.0),
            waypoint: Some((
                Ident::new(name).unwrap(),
                mark("X", PointKind::Ndb, [0.0, 0.0]).sign,
            )),
            is_overflown: false,
            is_active: false,
        }),
    );
    let seen = of(&about(84.0, MapRange::FIRST.turned(3)), route);
    let words = every_word(&seen);
    assert!(words.contains(&"BEFORE".to_owned()) && !words.contains(&"BEYOND".to_owned()));
    let way = chains(&seen, MAGENTA, 5.0);
    assert_eq!(way.len(), 1, "{way:?}");
    assert!(
        way[0]
            .iter()
            .all(|[x, y]| (x - RING.x).abs() < 1.0 && *y < 394.0)
    );
    // A page about a waypoint on the maps while the aircraft is beyond them.
    let subject = Subject::Waypoint(Mark {
        at: at(84.8, -95.0),
        ..mark("HERE", PointKind::Vor, [0.0, 0.0])
    });
    let map = Map {
        subject,
        ..about(85.2, MapRange::FIRST)
    };
    let seen = shows(&map, &Layers::NONE);
    assert!(every_word(&seen).contains(&"HERE".to_owned()));
    assert!(areas(&seen, WHITE).iter().all(|area| area.len() < 5));
}

/// A pixel near the equator is far more of a mile than one in the middle of a map in the north, and a line there is
/// drawn all the same.
#[test]
fn a_line_is_there_as_far_as_the_map_reaches() {
    for (lat_deg, sign) in [(75.0, -1.0), (-75.0, 1.0), (0.0, 1.0)] {
        let map = about(lat_deg, MOST);
        // From the middle to the edge of the window the map goes over so many degrees.
        let to_edge = (0..75).map(f64::from).take_while(|part| {
            let there = LatLon::new(lat_deg + sign * part, -95.0);
            let at = Field::WHOLE.view(&map).unwrap().of(there).unwrap();
            Field::WHOLE.window.contains(at)
        });
        let edge = lat_deg + sign * to_edge.last().unwrap();
        let ends = [-96.0, -94.0].map(|lon_deg| Spot::of(LatLon::new(edge, lon_deg)));
        let line = Line::Straight(ends);
        let seen = of(
            &map,
            Route::of([piece(line, Along::Course, Stands::Active)], []),
        );
        assert_eq!(chains(&seen, MAGENTA, 5.0).len(), 1, "{lat_deg} {edge}");
    }
}
