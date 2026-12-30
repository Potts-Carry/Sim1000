// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Directions from true north, and places with seconds.

use super::*;

/// What is written in white with both.
fn white(page: NearestPage) -> Vec<(String, At)> {
    let units = Units {
        north: North::True,
        position: PositionFormat::Seconds,
        ..Units::default()
    };
    let display = MultiFunctionDisplay {
        nearest: Some(Nearby::Waypoints(page)),
        units,
        ..MultiFunctionDisplay::default()
    };
    texts(&right(&display).pop().unwrap(), WHITE)
}

/// [2: SYS-448]
#[test]
fn a_bearing_from_true_north_has_its_letter_before_the_distance() {
    let faces = Faces::load().unwrap();
    let [large, small] = way_letters(North::True);
    for way in [[288.0, 20.8], [88.0, 9.8], [188.0, 199.0]] {
        for mut page in [beacons(), of_an_airport::airports()] {
            let line = page.list.lines.as_mut().unwrap()[0].as_mut().unwrap();
            line.way.bearing = Some(Bearing(way[0]));
            line.way.distance_nm = Some(way[1]);
            let mut line = white(page);
            line.retain(|(_, at)| (at[1] - FIRST).abs() < 5.0);
            line.sort_by(|one, other| one.1[0].total_cmp(&other.1[0]));
            let [bearing, letter, distance, unit] = &line[..] else {
                panic!("{line:?}");
            };
            assert_eq!([letter, unit].map(|(word, _)| word.as_str()), ["T", "NM"]);
            let ends = |(word, at): &(String, At), size| {
                at[0] + faces.width(WAY.face, size, word).unwrap()
            };
            let gap = distance.1[0] - ends(letter, small.size);
            assert!(gap > 2.5, "{gap} between {letter:?} and {distance:?}");
            assert!(ends(bearing, large.size) <= letter.1[0] + 0.1);
        }
    }
}

/// A radial counts from the north of its station.
///
/// [2: SYS-448]
#[test]
fn the_radial_of_a_reference_has_no_letter() {
    for page in [intersections(), own()] {
        let lines = page.list.all;
        let all = white(page);
        let letters = all.iter().filter(|(word, _)| word == "T").count();
        assert_eq!(letters, lines, "{all:?}");
    }
}

#[test]
fn the_place_of_a_waypoint_can_have_seconds() {
    for page in [beacons(), ranges(), intersections(), visual_points(), own()] {
        let sort = page.sort;
        let all = white(page);
        for figures in ["39\u{b0}07'13.2\"", "095\u{b0}41'13.2\""] {
            let is_there = all.iter().any(|(word, _)| word == figures);
            assert!(is_there, "{figures} on {sort:?}: {all:?}");
        }
    }
}
