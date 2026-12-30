// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The stored plan at the cursor lies on the map beside the list.

use super::changed::EDIT;
use super::*;
use crate::map::{Map, Room, Subject};

impl Flight {
    fn map(&self) -> Map {
        self.right().map.unwrap()
    }

    fn previewed(&self) -> Vec<String> {
        assert!(matches!(self.map().subject, Subject::Preview(_)));
        let points = self.layers.preview.route.points.iter();
        points
            .map(|point| point.name.ident().unwrap().as_str().to_owned())
            .collect()
    }
}

/// The plan at the cursor is drawn alone, with its middle in that of the map, and without a cursor there is none.
///
/// [2: MAP-277 invalid]
#[test]
fn the_plan_at_the_cursor_is_drawn() {
    let mut flight = with_three();
    assert_eq!(
        (flight.map().room, flight.map().subject),
        (Room::BesidePlan, Subject::Aircraft)
    );
    flight.set_up(&[Act::PushFms]);
    for names in [["A", "B"], ["C", "D"], ["E", "F"]] {
        assert_eq!(flight.previewed(), names);
        // They lie at the equator and a degree to the north of it.
        let middle = flight.map().middle().unwrap();
        assert!((middle.lat_deg - 0.5).abs() < 1e-6, "{middle:?}");
        flight.set_up(&[Act::SmallFms(1)]);
    }
    // A place without a plan.
    assert_eq!(flight.map().subject, Subject::Aircraft);
    flight.set_up(&[Act::SmallFms(-3)]);
    assert_eq!(flight.previewed(), ["A", "B"]);
    flight.set_up(&[Act::PushFms]);
    assert_eq!(flight.map().subject, Subject::Aircraft);
    // The active plan is as it was.
    assert_eq!(
        super::super::map::route::named(&flight).0,
        ["AAAA", "ONE", "TWO", "BBBB"]
    );
}

/// Another plan at the same place is another way, and so is the one that is open after each change of it.
///
/// [2: MAP-277 normal]
#[test]
fn a_change_is_drawn_at_once() {
    let mut flight = with_three();
    flight.set_up(&[Act::PushFms]);
    assert_eq!(flight.previewed(), ["A", "B"]);
    flight.stored.delete(0).unwrap();
    flight.stored.keep(&through(&["X", "Y", "Z"])).unwrap();
    flight.set_up(&[]);
    assert_eq!(flight.previewed(), ["X", "Y", "Z"]);
    flight.set_up(&[EDIT]);
    assert_eq!(flight.right().title, "Stored Flight Plan");
    assert_eq!(flight.map().room, Room::BesidePlan);
    assert_eq!(flight.previewed(), ["X", "Y", "Z"]);
    flight.set_up(&[Act::LargeFms(3), Act::Clear, Act::Enter]);
    assert_eq!(flight.previewed(), ["X", "Z"]);
}

/// The list of the active plan leaves less room than a column of boxes, and in the wide view there is no map.
#[test]
fn the_map_beside_the_active_plan_is_about_the_aircraft() {
    let mut flight = Flight::new(&[&corner]);
    flight.set_up(&[Act::FlightPlan]);
    assert_eq!(
        (flight.map().room, flight.map().subject),
        (Room::BesidePlan, Subject::Aircraft)
    );
    let range = flight.map().range;
    flight.set_up(&[Act::Softkey(5), Act::Softkey(5)]);
    assert!(flight.right().around_plan.columns.is_some());
    assert_eq!(flight.right().map, None);
    flight.set_up(&[Act::Range(3)]);
    flight.set_up(&[Act::Softkey(6)]);
    assert_eq!(flight.map().range, range);
    flight.set_up(&[Act::Range(1)]);
    assert!(flight.map().range > range);
}
