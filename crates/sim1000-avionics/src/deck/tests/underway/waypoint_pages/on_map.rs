// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The maps beside the boxes of a waypoint.

use super::*;
use crate::map::{Map, Orientation, Room, Subject};

impl Crew {
    fn map(&self) -> Map {
        self.display().map.unwrap()
    }

    /// What is on the map when every kind had its turn.
    fn on_map(&mut self) -> Vec<String> {
        (0..10).for_each(|_| self.work(&[]));
        let marks = self.flight.layers.marks.iter();
        let mut names: Vec<_> = marks.map(|mark| mark.name.as_str().to_owned()).collect();
        names.sort();
        names
    }

    /// The direction in which the nose or the track points is up on the maps.
    fn turned_to(&mut self, orientation: Orientation) {
        self.flight.deck.counted.setup.map.orientation = orientation;
    }
}

/// The waypoint of the page is in the middle, whatever its kind, and north is up. The map stays when nobody knows any
/// more where the aircraft is.
///
/// [2: MAP-275 normal] [2: WPT-009]
#[test]
fn a_waypoint_is_in_the_middle_of_the_map_of_its_page() {
    let ways = [Orientation::Track, Orientation::Heading, Orientation::North];
    let idents = ["KLSD", "HORRO", "TO", "TOP", "AADIV"];
    for ((page, ident), way) in idents.into_iter().enumerate().zip(ways.into_iter().cycle()) {
        let mut crew = Crew::on(page, &[]);
        crew.turned_to(way);
        // The page of the airports has the nearest one, and the others none until one is entered.
        crew.work(&[]);
        assert_eq!(crew.map().subject == Subject::Aircraft, page > 0);
        crew.enter(ident);
        if crew.page().duplicates.is_some() {
            crew.work(&[Act::Enter]);
        }
        let waypoint = crew.page().waypoint.unwrap();
        let map = crew.map();
        assert_eq!(map.room, Room::BesideColumn);
        let Subject::Waypoint(mark) = map.subject else {
            panic!("{ident}: {:?}", map.subject);
        };
        assert_eq!(
            (mark.name.as_str(), waypoint.ident.as_str()),
            (ident, ident)
        );
        assert_eq!(mark.sign, waypoint.sign());
        assert!(map.middle().unwrap().distance_nm(waypoint.at) < 0.01);
        assert_eq!((map.orientation, map.up_deg), (Orientation::North, 0.0));
        assert_eq!(map.at.either(), crew.flight.at);
        crew.flight.at = None;
        (0..200).for_each(|_| crew.work(&[]));
        assert_eq!(crew.map().at.either(), None);
        assert_eq!(crew.map().middle(), map.middle());
    }
}

/// Until the crew has chosen a waypoint the page of its own ones is about the aircraft.
///
/// [2: MAP-276 invalid]
#[test]
fn a_page_without_a_waypoint_has_the_aircraft_in_the_middle() {
    let mut crew = Crew::new(&[]);
    crew.open_own();
    assert_eq!(
        (crew.map().room, crew.map().subject),
        (Room::BesideColumn, Subject::Aircraft)
    );
    crew.work(&[Act::PushFms]);
    crew.make("Q");
    let Subject::Waypoint(mark) = crew.map().subject else {
        panic!("{:?}", crew.map().subject);
    };
    assert_eq!(mark.name.as_str(), "Q");
    assert_eq!(mark.sign.kind, PointKind::User);
}

/// What lies round the waypoint is on its map, and not what lies round the aircraft.
#[test]
fn the_symbols_are_those_round_the_middle() {
    let mut crew = Crew::new(&[]);
    crew.flight.at = Some(LatLon::new(3.0, 0.1));
    assert_eq!(crew.on_map(), ["BVO", "TO", "TO"]);
    crew.open(3);
    crew.enter("BVO");
    assert_eq!(crew.on_map(), ["BVO", "TO", "TOP"]);
}

/// The aircraft is in the middle, and the map says to which of the nearest waypoints the line leads: the one with the
/// arrow. The direction at the top is that of all maps.
///
/// [2: WPT-070] [2: MAP-275 limit]
#[test]
fn the_nearest_waypoints_lie_round_the_aircraft() {
    let mut crew = Crew::among_airports();
    crew.turned_to(Orientation::Track);
    crew.work(&[Act::PushFms]);
    let mut seen = Vec::new();
    for _ in 0..3 {
        let map = crew.map();
        let Subject::Nearest(mark) = map.subject else {
            panic!("{:?}", map.subject);
        };
        assert_eq!(mark.name.as_str(), crew.selected().waypoint.ident.as_str());
        assert_eq!(
            (map.middle(), map.room),
            (crew.flight.at, Room::BesideColumn)
        );
        assert_eq!(map.orientation, Orientation::Track);
        seen.push(mark);
        crew.work(&[Act::LargeFms(1)]);
    }
    assert!(seen[0] != seen[1] && seen[1] != seen[2]);
    for page in 0..6 {
        let mut crew = Crew::new(&[]);
        crew.open_nearest(page);
        assert_eq!(crew.map().room, Room::BesideColumn);
        let selected = crew.nearest().selected.map(|one| one.waypoint.ident);
        let mark = crew.map().subject.mark().map(|mark| mark.name);
        assert_eq!(
            selected.as_ref().map(Ident::as_str),
            mark.as_ref().map(crate::map::ShortName::as_str)
        );
    }
}

/// Where nobody knows the place of the aircraft there is no nearest waypoint, and no map either.
///
/// [2: WPT-070 invalid]
#[test]
fn without_a_place_there_is_no_nearest_waypoint_on_the_map() {
    let mut crew = Crew::among_airports();
    crew.flight.at = None;
    (0..200).for_each(|_| crew.work(&[]));
    let map = crew.map();
    assert_eq!((map.subject, map.middle()), (Subject::Aircraft, None));
    assert_eq!(crew.on_map(), Vec::<String>::new());
}
