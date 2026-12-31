// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What stands on a map whatever is planned.

mod route;

use avionics_base::memory::Ident;
use avionics_base::navdata::PointKind;
use sim_glass::{Faces, Rgba8};
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::leg_name::{LegEnd, LegName};
use sim1000_avionics::map::{
    Along, Line, MapRange, Marks, Orientation, Piece, Route, RoutePoint, Spot, Stands,
};
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::waypoint::Sign;

mod airspaces;
mod extensions;
mod far_north;
mod flown;
mod full;
mod hold;
mod marks;
mod mini;
mod on_flight;
mod pointer;
mod subject;
mod turned;
mod vectors;
mod way_down;

use super::*;
use crate::MultiFunctionFace;
use crate::colours::{BLACK, CYAN, MAGENTA, WHITE};
use crate::seen::{Seen, Shape, areas, right, scene, texts};

const HERE: LatLon = LatLon::new(39.0, -95.0);
const RING: Point = Field::WHOLE.ring.0;

fn map() -> Map {
    Map {
        at: Placed::Measured(Some(HERE)),
        nose_deg: Some(0.0),
        ..Map::default()
    }
}

fn of(map: &Map, route: Route) -> Vec<Seen> {
    with(map, route, Marks::of([], []))
}

fn with(map: &Map, route: Route, marks: Marks) -> Vec<Seen> {
    let layers = Layers {
        route,
        marks,
        ..Layers::NONE
    };
    shows(map, &layers)
}

fn scenes(map: &Map, layers: &Layers) -> Vec<Vec<u8>> {
    let mut buffers = CanvasBuffers::new(Faces::load().unwrap());
    let field = Field::of(map.room);
    field.scenes(&mut buffers, map, layers).unwrap()
}

/// Everything on the map, the lowest first.
fn shows(map: &Map, layers: &Layers) -> Vec<Seen> {
    let scenes = scenes(map, layers);
    scenes.iter().flat_map(|one| scene(one)).collect()
}

/// The name of a leg to this waypoint.
fn called(waypoint: &str) -> LegName {
    LegName {
        end: LegEnd::Point(Ident::new(waypoint).unwrap()),
        ..LegName::default()
    }
}

fn every_word(seen: &[Seen]) -> Vec<String> {
    let words = seen.iter().filter_map(|one| match &one.shape {
        Shape::Text(word, ..) if !one.face.is_some_and(sim_glass::is_rim) => Some(word.clone()),
        _ => None,
    });
    words.collect()
}

fn alone(map: &Map) -> Vec<Seen> {
    of(map, Route::of([], []))
}

/// The place `nm` from the aircraft on this true course.
fn off(course_deg: f64, nm: f64) -> Spot {
    Spot::of(HERE.moved(course_deg, nm))
}

fn piece(line: Line, along: Along, stands: Stands) -> Piece {
    Piece {
        line,
        along,
        stands,
        is_next: false,
    }
}

/// Asserts that two places of the screen are one, but for half a unit.
fn assert_at(one: [f32; 2], other: [f32; 2]) {
    let off = (one[0] - other[0]).hypot(one[1] - other[1]);
    assert!(off < 0.5, "{one:?} {other:?}");
}

/// Where the lines of this colour and width lead.
fn chains(seen: &[Seen], colour: Rgba8, width: f32) -> Vec<Vec<[f32; 2]>> {
    let its = seen.iter().filter(|one| one.colour == colour);
    its.filter_map(|one| match &one.shape {
        Shape::Line(points, wide) if *wide == width => Some(points.clone()),
        _ => None,
    })
    .collect()
}

/// The range is how far it is to the ring, on every range and whichever way is up.
///
/// [2: MAP-013] [2: MAP-035]
#[test]
fn the_ring_lies_as_far_from_the_aircraft_as_the_range_says() {
    for clicks in [-17, -10, -1, 0, 3, 6] {
        for up_deg in [0.0, 116.0, 300.0] {
            let range = MapRange::FIRST.turned(clicks);
            let map = Map {
                range,
                up_deg,
                ..map()
            };
            let to = off(up_deg, range.metres() / 1_852.0);
            let line = Line::Straight([Spot::of(HERE), to]);
            let route = Route::of([piece(line, Along::Course, Stands::Active)], []);
            let seen = of(&map, route);
            let way = &chains(&seen, MAGENTA, 5.0)[0];
            assert_at(way[0], [587.0, 393.0]);
            let end = way[way.len() - 1];
            // Mercator draws a mile farther north larger.
            let long = 393.0 - end[1];
            assert!((end[0] - 587.0).abs() < 1.0 + long / 20.0, "{end:?}");
            assert!((long / 174.0 - 1.0).abs() < 0.08, "{range:?} {long}");
        }
    }
    let ring = alone(&map());
    assert!(ring.iter().any(|one| {
        one.colour == WHITE && one.shape == Shape::Arc([587.0, 393.0], 174.0, [0.0, 360.0])
    }));
}

/// The range stands on the ring in cyan, with the unit smaller behind it.
///
/// [2: MAP-036]
#[test]
fn the_range_stands_on_the_ring() {
    for (clicks, figure, unit) in [(0, "25", "NM"), (-9, "0.75", "NM"), (-17, "250", "FT")] {
        let map = Map {
            range: MapRange::FIRST.turned(clicks),
            ..map()
        };
        let words = texts(&alone(&map), CYAN);
        let its = |word: &str| words.iter().find(|(text, _)| text == word).cloned();
        let (figure, unit) = (its(figure).unwrap(), its(unit).unwrap());
        assert!(figure.1[0] < unit.1[0]);
        let from = [figure.1[0] - 587.0, figure.1[1] - 393.0];
        assert!((from[0].hypot(from[1]) - 185.0).abs() < 20.0, "{from:?}");
    }
}

/// Over a range that the map has chosen there is a word that says so, in the same box, which is higher for that.
///
/// [2: MAP-086] [2: MAP-300]
#[test]
fn the_box_says_that_the_map_has_chosen_the_range() {
    for room in [
        Room::Whole,
        Room::BesideColumn,
        Room::Inset,
        Room::InsetAtRight,
        Room::Compass,
    ] {
        let map = Map {
            room,
            orientation: Orientation::Heading,
            ..map()
        };
        let auto = |is_auto| texts(&alone(&Map { is_auto, ..map }), CYAN);
        let place = |words: &[(String, [f32; 2])], word: &str| {
            words
                .iter()
                .find(|(text, _)| text == word)
                .map(|(_, at)| *at)
        };
        assert_eq!(place(&auto(false), "AUTO"), None);
        let words = auto(true);
        let (word, figure) = (place(&words, "AUTO").unwrap(), place(&words, "25").unwrap());
        let high = Field::of(room).box_high;
        assert!((figure[1] - word[1] - 0.62 * high).abs() < 0.1, "{room:?}");
        // What says which way is up stays clear of it.
        let window = Field::of(room).window;
        assert!(word[1] - 0.41 * high > window.y + 17.5, "{room:?}");
    }
}

/// The label says which way is up, and the arrow leads to the north.
///
/// [2: MAP-037] [2: MAP-068]
#[test]
fn the_corner_says_which_way_is_up() {
    for (orientation, up_deg, label) in [
        (Orientation::North, 0.0, "NORTH UP"),
        (Orientation::Track, 90.0, "TRK UP"),
        (Orientation::Heading, 180.0, "HDG UP"),
    ] {
        let map = Map {
            orientation,
            up_deg,
            ..map()
        };
        let seen = alone(&map);
        let words = texts(&seen, CYAN);
        let (_, at) = words.iter().find(|(text, _)| text == label).unwrap();
        assert_at(*at, [195.5, 65.5]);
        let mut arrows = seen.iter().filter_map(|one| match &one.shape {
            Shape::Area(points) if points.len() == 4 && points[0][1] < 130.0 => Some(points),
            _ => None,
        });
        let arrow = arrows.next_back().unwrap();
        let [x, y] = [arrow[0][0] - 177.0, arrow[0][1] - 100.0];
        let leads_deg = f64::from(x.atan2(-y).to_degrees()).rem_euclid(360.0);
        assert!(
            (leads_deg - (360.0 - up_deg) % 360.0).abs() < 1.0,
            "{leads_deg}"
        );
        assert!(texts(&seen, BLACK).iter().any(|(text, at)| {
            text == "N" && (at[0] - 177.0).abs() < 1.0 && (at[1] - 100.0).abs() < 1.0
        }));
    }
}

/// The nose of the sign is turned as the aircraft flies, and without a direction a disc stands there.
///
/// [2: MAP-010] [2: MAP-206]
#[test]
fn the_sign_of_the_aircraft_stands_in_the_ring() {
    for (up_deg, nose_deg) in [(0.0, 0.0), (0.0, 90.0), (116.0, 130.0)] {
        let map = Map {
            up_deg,
            nose_deg: Some(nose_deg),
            ..map()
        };
        let body = &areas(&alone(&map), WHITE)[0];
        // The body is long and narrow, and its first corners are those of the nose.
        let [x, y] = [body[0][0] - RING.x, body[0][1] - RING.y];
        let leads_deg = f64::from(x.atan2(-y).to_degrees()).rem_euclid(360.0);
        assert!((leads_deg - (nose_deg - up_deg)).abs() < 4.0, "{leads_deg}");
        assert!((x.hypot(y) - 16.6).abs() < 0.2);
    }
    let map = Map {
        nose_deg: None,
        ..map()
    };
    let seen = alone(&map);
    assert!(areas(&seen, WHITE).is_empty());
    let discs: Vec<_> = seen
        .iter()
        .filter_map(|one| match one.shape {
            Shape::Disc([587.0, 393.0], radius) => Some(radius),
            _ => None,
        })
        .collect();
    assert_eq!(discs, [18.5, 15.5, 12.5, 3.0]);
}

/// [2: MAP-207] [2: MAP-223]
#[test]
fn a_reckoned_place_is_signed() {
    let signs = |map: &Map| texts(&alone(map), AMBER);
    assert!(signs(&map()).is_empty());
    let reckoned = Map {
        at: Placed::Reckoned(Some(HERE)),
        ..map()
    };
    let signs = signs(&reckoned);
    assert_eq!(signs[0].0, "DR");
    // It begins half its width to the left of the middle.
    let [x, y] = signs[0].1;
    assert!((570.0..580.0).contains(&x) && y == 393.0);
}

/// There is no aircraft, no plan and no ground where nobody knows the place, and no place that is none.
///
/// [2: MAP-266 invalid]
#[test]
fn without_a_place_there_is_no_map() {
    let line = Line::Straight([off(0.0, 1.0), off(90.0, 5.0)]);
    let route = Route::of([piece(line, Along::Course, Stands::Active)], []);
    let nowhere = [
        None,
        Some(LatLon::new(f64::NAN, 0.0)),
        Some(LatLon::new(0.0, f64::INFINITY)),
        Some(LatLon::new(91.0, 0.0)),
    ];
    for at in nowhere {
        for at in [Placed::Measured(at), Placed::Reckoned(at)] {
            let map = Map { at, ..map() };
            let seen = of(&map, route);
            assert_eq!(seen.len(), 1, "{seen:?}");
            assert_eq!(texts(&seen, AMBER)[0].0, "NO GPS POSITION");
            assert_eq!(Field::WHOLE.ground(&map), None);
        }
    }
}

/// The ground lies where the symbols are, and where nobody draws it the rest of the picture is there all the same.
#[test]
fn the_ground_is_asked_for_beneath_the_map() {
    let shown = MultiFunctionDisplay {
        map: Some(Map {
            up_deg: 40.0,
            ..map()
        }),
        ..MultiFunctionDisplay::default()
    };
    let frame = MultiFunctionFace::new()
        .unwrap()
        .frame(&shown, &Layers::NONE);
    let frame = frame.unwrap();
    let views: Vec<_> = frame.maps().collect();
    assert_eq!(views.len(), 1);
    assert_eq!(views[0].rect, Rect::new(152.0, 56.0, 872.0, 682.0));
    let MapContent::TopDown(view) = views[0].content else {
        panic!("{views:?}");
    };
    let at = view.projection.project(HERE.lat_deg, HERE.lon_deg);
    assert_at([at.x, at.y], [587.0, 393.0]);
    // What is black is beside it.
    let scenes = right(&shown);
    let window = Rect::new(152.0, 56.0, 872.0, 682.0);
    let black = areas(&scenes[0], BLACK);
    let size = |area: &Vec<[f32; 2]>| (area[2][0] - area[0][0]) * (area[2][1] - area[0][1]);
    let beside = black.iter().map(size).sum::<f32>();
    assert!(
        (beside - (1_024.0 * 768.0 - 872.0 * 682.0)).abs() < 1.0,
        "{beside}"
    );
    for area in black {
        let [x, y] = [0, 1].map(|axis| area.iter().map(|at| at[axis]).sum::<f32>() / 4.0);
        assert!(!window.inset(1.0).contains(pt(x, y)), "{area:?}");
    }
    let dark = right(&MultiFunctionDisplay::default());
    assert_eq!(areas(&dark[0], BLACK).len(), 1);
}

/// Requested ground detail reflects map declutter, terrain overlay mode, and hazard-page gating.
#[test]
fn ground_detail_follows_declutter_terrain_and_traffic() {
    use sim1000_avionics::terrain::{TerrainBadge, TerrainOverlayMode};
    let detail_of = |map: &Map| {
        let MapContent::TopDown(view) = Field::WHOLE.ground(map).unwrap().content else {
            panic!("expected TopDown view");
        };
        view.detail
    };
    let badge = |overlay| {
        Some(TerrainBadge {
            overlay,
            alert: None,
            is_silenced: false,
            is_inhibited: false,
            uncharted: false,
            testing: false,
            on_ground: false,
            ground_ft: None,
            clearance_ft: None,
            has_data: false,
        })
    };
    let full = detail_of(&Map {
        detail: Detail::All,
        terrain: None,
        ..map()
    });
    assert!(!full.topography);
    assert!(full.water && full.small_water && full.roads && full.places && full.borders);
    assert!(full.airport_surface && full.taxiway_names);
    assert!(!full.white && !full.night);

    for decluttered in [Detail::Three, Detail::Two, Detail::One] {
        let d = detail_of(&Map {
            detail: decluttered,
            terrain: badge(TerrainOverlayMode::Topo),
            ..map()
        });
        assert!(d.topography, "{decluttered:?}");
        assert!(d.water && d.airport_surface && d.taxiway_names);
        assert!(!d.small_water && !d.roads && !d.places && !d.borders);
    }

    assert!(
        !detail_of(&Map {
            terrain: badge(TerrainOverlayMode::Relative),
            ..map()
        })
        .topography
    );
    assert!(
        !detail_of(&Map {
            terrain: badge(TerrainOverlayMode::Off),
            ..map()
        })
        .topography
    );
    assert!(
        !detail_of(&Map {
            is_terrain: true,
            terrain: badge(TerrainOverlayMode::Topo),
            ..map()
        })
        .topography
    );
    assert_eq!(
        Field::WHOLE.ground(&Map {
            is_traffic: true,
            ..map()
        }),
        None
    );
    assert_eq!(Field::of(Room::Compass).ground(&map()), None);
}

/// The map that cannot be drawn is crossed out, and everything beside it is as it was.
#[test]
fn a_map_that_fails_takes_nothing_with_it() {
    let fine = MultiFunctionDisplay {
        map: Some(map()),
        ..MultiFunctionDisplay::default()
    };
    let broken = MultiFunctionDisplay {
        map: Some(Map {
            nose_deg: Some(f64::NAN),
            ..map()
        }),
        ..fine
    };
    let [fine, broken] = [fine, broken].map(|shown| right(&shown));
    assert_eq!(fine[..6], broken[..6]);
    let red = Rgba8::rgb(255, 0, 0);
    let crosses = |scenes: &[Vec<Seen>]| {
        let its = scenes.iter().map(|scene| chains(scene, red, 1.5).len());
        its.sum::<usize>()
    };
    assert_eq!(crosses(&fine[6..]), 0);
    assert!(crosses(&broken[6..]) >= 2);
}
