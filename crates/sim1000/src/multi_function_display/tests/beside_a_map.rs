// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Pages whose boxes stand beside a map.

use avionics_base::earth::LatLon;
use avionics_base::navdata::PointKind;
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::key_window::KeyWindow;
use sim1000_avionics::map::{
    Along, Line, Map, Mark, Piece, Preview, Room, Route, Spot, Stands, Subject,
};
use sim1000_avionics::nearest_page::{Nearby, Sort as Nearest};
use sim1000_avionics::waypoint_page::Sort;

use super::*;
use crate::colours::BLACK;
use crate::multi_function_display::{nearest_page, user_page, waypoint_page};
use crate::procedure_loading::tests::departure;
use crate::seen::{At, Seen, areas, scene};

/// Where the aircraft is, and the middle of the ring.
const HERE: LatLon = LatLon::new(39.0, -96.0);
const MIDDLE: At = [446.0, 393.0];
/// The boxes stand to the right of this.
const EDGE: f32 = 740.0;

fn about(subject: Subject) -> Option<Map> {
    Some(Map {
        room: Room::BesideColumn,
        subject,
        at: Placed::Measured(Some(HERE)),
        ..Map::default()
    })
}

/// Everything that is drawn of a display.
fn all(shown: &MultiFunctionDisplay, layers: &Layers) -> Vec<Seen> {
    let frame = MultiFunctionFace::new()
        .unwrap()
        .frame(shown, layers)
        .unwrap();
    let scenes = frame.sheets.iter().flat_map(|sheet| &sheet.scenes);
    scenes.flat_map(|slot| scene(&slot.scene)).collect()
}

/// Where a word stands in one of these colours, on the map and in the boxes.
fn places(seen: &[Seen], word: &str) -> [Vec<At>; 2] {
    let all = [WHITE, CYAN, BLACK].into_iter();
    let all = all.flat_map(|colour| texts(seen, colour));
    let its = all.filter(|(it, _)| it == word).map(|(_, at)| at);
    let (map, boxes) = its.partition(|[x, _]| *x < EDGE);
    [map, boxes]
}

/// The arrow stands in the line of the airport to which the dashes lead.
///
/// [2: WPT-041]
#[test]
fn the_nearest_airport_has_an_arrow_and_a_dashed_line() {
    let its =
        nearest_page::tests::waypoint("K59", PointKind::Airport, ["Earhart", "Atchison", "KS"]);
    let ways = [("K59", [63.0, 16.0]), ("KFLV", [103.0, 23.7])];
    let page = nearest_page::tests::page(Nearest::Airports, its, &ways);
    let shown = MultiFunctionDisplay {
        map: about(Subject::Nearest((&its).into())),
        nearest: Some(Nearby::Waypoints(page)),
        ..MultiFunctionDisplay::default()
    };
    let seen = all(&shown, &Layers::NONE);
    let [on_map, in_list] = places(&seen, "K59");
    let line = in_list[0][1];
    let arrows = areas(&seen, WHITE);
    let is_there = |area: &Vec<At>| {
        let mut corners = area.iter();
        corners.all(|[x, y]| (EDGE..in_list[0][0]).contains(x) && (y - line).abs() < 12.0)
    };
    assert!(arrows.iter().any(is_there), "{arrows:?}");
    // The label stands above the airport.
    let end = [on_map[0][0], on_map[0][1] + 22.5];
    let long = (end[0] - MIDDLE[0]).hypot(end[1] - MIDDLE[1]);
    let dashes: Vec<_> = lines(&seen, WHITE, 2.0).into_iter().collect();
    let on_the_way = dashes.iter().filter(|dash| {
        dash.iter().all(|at| {
            let [x, y] = [at[0] - MIDDLE[0], at[1] - MIDDLE[1]];
            let aside = (x * (end[1] - MIDDLE[1]) - y * (end[0] - MIDDLE[0])) / long;
            aside.abs() < 1.5 && x.hypot(y) < long + 8.0
        })
    });
    let count = on_the_way.count();
    assert!(count >= 9, "{count} of {dashes:?} to {end:?}");
}

/// In the boxes stand its name and its place, on the map its name above it in the middle.
///
/// [2: WPT-052]
#[test]
fn each_kind_of_waypoint_has_its_place_on_a_map_and_in_figures() {
    let own = user_page::tests::with_two(None);
    let mut all_kinds: Vec<_> = [
        waypoint_page::tests::intersection(),
        waypoint_page::tests::navaid(Sort::Vor),
        waypoint_page::tests::navaid(Sort::Ndb),
        waypoint_page::tests::visual_point(),
    ]
    .into_iter()
    .map(|page| {
        let mark = Mark::from(page.waypoint.as_ref().unwrap());
        let shown = MultiFunctionDisplay {
            waypoint: Some(page),
            ..MultiFunctionDisplay::default()
        };
        (mark, shown)
    })
    .collect();
    all_kinds.push((
        own.point.as_ref().unwrap().into(),
        MultiFunctionDisplay {
            user: Some(own),
            ..MultiFunctionDisplay::default()
        },
    ));
    for (mark, shown) in all_kinds {
        let shown = MultiFunctionDisplay {
            map: about(Subject::Waypoint(mark)),
            ..shown
        };
        let seen = all(&shown, &Layers::NONE);
        let [on_map, in_boxes] = places(&seen, mark.name.as_str());
        assert!(!in_boxes.is_empty());
        let [[x, y]] = on_map[..] else {
            panic!("{on_map:?}");
        };
        assert!((x - MIDDLE[0]).abs() < 1.0 && (MIDDLE[1] - y - 22.5).abs() < 1.0);
        let north = mark.at.place().lat_deg;
        let degrees = format!("{:02}\u{b0}", north as u8);
        let has_place = [WHITE, CYAN].into_iter().any(|colour| {
            let words = texts(&seen, colour);
            words
                .iter()
                .any(|(word, [x, _])| *x > EDGE && word.starts_with(&degrees))
        });
        assert!(has_place, "{degrees}");
    }
}

/// [2: PRC-019]
#[test]
fn a_departure_that_can_be_loaded_is_drawn_beside_its_boxes() {
    let there = Spot::of(HERE.moved(90.0, 10.0));
    let piece = Piece {
        line: Line::Straight([Spot::of(HERE), there]),
        along: Along::Course,
        stands: Stands::Ahead,
        is_next: false,
    };
    let mut layers = Layers {
        preview: Preview::NONE,
        ..Layers::NONE
    };
    layers.preview.route = Route::of([piece], []);
    let shown = MultiFunctionDisplay {
        map: about(Subject::Preview(HERE)),
        key: Some(KeyWindow::Loading(departure())),
        ..MultiFunctionDisplay::default()
    };
    let seen = all(&shown, &layers);
    let words = [
        "Airport",
        "Departure",
        "Runway",
        "Transition",
        "Sequence",
        "Load?",
    ];
    for word in words {
        let [on_map, in_boxes] = places(&seen, word);
        assert_eq!((on_map.len(), in_boxes.len()), (0, 1), "{word}");
    }
    assert!(!texts(&seen, CYAN).is_empty());
    let way = lines(&seen, WHITE, 5.0);
    let [[from, to]] = way[..] else {
        panic!("{way:?}");
    };
    assert!((from[0] - MIDDLE[0]).abs() < 1.0 && (to[0] - MIDDLE[0] - 69.6).abs() < 1.0);
}
