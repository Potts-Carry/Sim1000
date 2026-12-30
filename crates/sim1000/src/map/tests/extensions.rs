// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The lines that prolong the runways.

use sim1000_avionics::map::Extensions;

use super::marks::mark;
use super::*;

/// From the middle of the map to the east, and one that lies wholly outside.
fn layers() -> Layers {
    let line = |from_nm, to_nm| [from_nm, to_nm].map(|nm| off(90.0, nm));
    Layers {
        extensions: Extensions::of([line(2.0, 12.0), line(150.0, 160.0)]),
        ..Layers::NONE
    }
}

fn map_with(room: Room) -> Map {
    Map {
        has_extensions: true,
        room,
        ..map()
    }
}

/// White dashes on a dark line, as long as the runway is prolonged, and in no map that does not have them.
///
/// [2: MAP-146]
#[test]
fn a_runway_is_prolonged_by_a_dashed_line() {
    let seen = shows(&map_with(Room::Whole), &layers());
    let mut dashes = chains(&seen, WHITE, 1.5);
    dashes
        .iter_mut()
        .for_each(|dash| dash.sort_by(|one, other| one[0].total_cmp(&other[0])));
    dashes.sort_by(|one, other| one[0][0].total_cmp(&other[0][0]));
    let nm = 174.0 / 25.0;
    let [first, last] = [&dashes[0], &dashes[dashes.len() - 1]];
    assert!(dashes.iter().all(|dash| (dash[0][1] - 393.0).abs() < 1.0));
    assert!((first[0][0] - (587.0 + 2.0 * nm)).abs() < 7.0, "{first:?}");
    assert!((last[1][0] - (587.0 + 12.0 * nm)).abs() < 7.0, "{last:?}");
    for pair in dashes.windows(2) {
        let [gap, step] = [pair[1][0][0] - pair[0][1][0], pair[1][0][0] - pair[0][0][0]];
        assert!(
            (gap - 3.0).abs() < 0.1 && (step - 6.0).abs() < 0.1,
            "{pair:?}"
        );
    }
    assert_eq!(chains(&seen, BLACK, 2.5).len(), 1);
    let without = Map {
        has_extensions: false,
        ..map_with(Room::Whole)
    };
    assert_eq!(shows(&without, &layers()), alone(&without));
}

/// They are on the maps of both displays, below everything else.
///
/// [2: MAP-299]
#[test]
fn the_lines_lie_below_the_symbols() {
    for room in [Room::Whole, Room::Inset, Room::Compass] {
        let mut layers = layers();
        let its = [mark("KAAA", PointKind::Airport, [90.0, 5.0])];
        (layers.marks, layers.on_flight) = (Marks::of(its, []), Marks::of(its, []));
        let map = Map {
            orientation: Orientation::Heading,
            ..map_with(room)
        };
        let seen = shows(&map, &layers);
        let line = seen
            .iter()
            .position(|one| matches!(one.shape, Shape::Line(_, 1.5)));
        let symbol = seen
            .iter()
            .position(|one| matches!(one.shape, Shape::Disc(_, 8.0)));
        assert!(line.unwrap() < symbol.unwrap(), "{room:?}");
    }
}

/// What has no room or cannot be read is told as with the symbols.
///
/// [2: MAP-299 limit]
#[test]
fn it_is_said_when_lines_are_missing() {
    let line = [off(90.0, 2.0), off(90.0, 12.0)];
    for (count, words) in [(160, 0), (161, 1)] {
        let layers = Layers {
            extensions: Extensions::of([line].repeat(count)),
            ..Layers::NONE
        };
        let seen = shows(&map_with(Room::Whole), &layers);
        assert_eq!(texts(&seen, AMBER).len(), words, "{count}");
    }
}
