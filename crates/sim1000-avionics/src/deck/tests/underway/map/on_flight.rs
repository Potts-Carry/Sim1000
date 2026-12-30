// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The map of the flight display: where the crew has it, and what it does not take with it.

use avionics_base::navdata::NavDbError;

use super::marks::region::Region;
use super::marks::{airport_and_plan, settle, step_on};
use super::*;
use crate::flight_display::FlightDisplay;
use crate::map::Room;
use crate::softkeys::levels::Look;

const LEFT: Display = Display::Flight;
const RIGHT: Display = Display::MultiFunction;
/// The softkeys for the map, for its place, and the three of those, and the one back.
const TO_THE_MAP: Act = Act::Softkey(2);
const TO_THE_PLACE: Act = Act::Softkey(1);
const OFF: Act = Act::Softkey(1);
const INSET: Act = Act::Softkey(2);
const COMPASS: Act = Act::Softkey(3);
const BACK: Act = Act::Softkey(11);

fn shown(flight: &Flight, on: Display) -> FlightDisplay {
    match flight.deck.screen(on).unwrap() {
        Screen::Flight(running) => *running.unit.shown(),
        Screen::Start(_) => panic!("the page of the start is open"),
        Screen::Pages(_) => panic!("{on:?} has pages"),
    }
}

fn room(flight: &Flight, on: Display) -> Option<Room> {
    shown(flight, on).over_ground.map.map(|map| map.room)
}

/// The labels of the softkeys, and which of them has its bar on.
fn keys(flight: &Flight) -> Vec<(&'static str, bool)> {
    let row = shown(flight, LEFT).softkeys.into_iter().flatten();
    row.map(|key| (key.label, key.bar == Some(true))).collect()
}

/// Without a map its knob and its key do nothing: with the next one there is the range of before.
///
/// [2: MAP-002, MAP-005, MAP-006] [2: SYS-164, SYS-165] [2: PFD-086, PFD-087] [2: MAP-279]
#[test]
fn the_softkeys_put_the_map_in_one_of_two_places() {
    let mut flight = Flight::new(&[]);
    flight.step();
    assert_eq!(room(&flight, LEFT), None);
    let top = keys(&flight);
    flight.work(&[Act::Range(3), TO_THE_MAP, Act::Softkey(2)]);
    let detail = detail_key(&flight, LEFT).unwrap();
    assert_eq!(detail.look, Look::Subdued);
    flight.work(&[TO_THE_PLACE]);
    for (key, label, its) in [
        (INSET, "Inset Map", Some(Room::Inset)),
        (COMPASS, "HSI Map", Some(Room::Compass)),
        (OFF, "Map Off", None),
        (COMPASS, "HSI Map", Some(Room::Compass)),
        (INSET, "Inset Map", Some(Room::Inset)),
        (OFF, "Map Off", None),
        (INSET, "Inset Map", Some(Room::Inset)),
    ] {
        flight.work(&[key]);
        assert_eq!(room(&flight, LEFT), its);
        let places = ["Map Off", "Inset Map", "HSI Map"];
        let keys = keys(&flight).into_iter();
        let keys = keys.filter(|(its, _)| places.contains(its));
        assert!(keys.eq(places.map(|its| (its, its == label))));
    }
    flight.work(&[BACK, BACK]);
    assert_eq!(keys(&flight), top);
    let map = map(&flight, LEFT).unwrap();
    assert_eq!((map.range, map.detail), (MapRange::FIRST, Detail::All));
    flight.work(&[Act::Range(3)]);
    assert_ne!(range(&flight, LEFT), MapRange::FIRST);
}

/// Both displays have the instruments then, and one map.
///
/// [2: MAP-003]
#[test]
fn in_reversion_the_inset_stands_at_the_right() {
    let mut flight = Flight::new(&[]);
    flight.work(&TO_INSET);
    flight.work(&[Act::DisplayBackup]);
    for on in Display::ALL {
        assert_eq!(room(&flight, on), Some(Room::InsetAtRight));
    }
    // The key for the map has another place there.
    flight.work_on(RIGHT, &[Act::Softkey(3), TO_THE_PLACE, COMPASS]);
    for on in Display::ALL {
        assert_eq!(room(&flight, on), Some(Room::Compass));
    }
}

/// [2: PFD-213]
#[test]
fn at_an_unusual_attitude_the_inset_goes_and_comes_back() {
    for (key, its) in [(INSET, Room::Inset), (COMPASS, Room::Compass)] {
        let mut flight = Flight::new(&[]);
        flight.work(&[TO_THE_MAP, TO_THE_PLACE, key]);
        for (pitch, is_unusual) in [(0.0, false), (60.0, true), (0.0, false)] {
            flight.says.pitch_deg = Some(pitch);
            (0..200).for_each(|_| flight.step());
            assert_eq!(shown(&flight, LEFT).is_unusual, is_unusual);
            let is_there = !is_unusual || its == Room::Compass;
            assert_eq!(room(&flight, LEFT), is_there.then_some(its));
        }
    }
}

/// Whatever is set for the maps. Without the heading or the variation nothing says how it lies.
///
/// [2: MAP-280 normal]
#[test]
fn in_the_compass_the_heading_is_up() {
    let mut flight = eastward();
    flight.work(&[TO_THE_MAP, TO_THE_PLACE, COMPASS]);
    for set in [Orientation::North, Orientation::Track, Orientation::Heading] {
        turned_to(&mut flight, set);
        let map = map(&flight, LEFT).unwrap();
        assert_eq!((map.orientation, map.up_deg), (Orientation::Heading, 60.0));
    }
    let lost: [Lose; 2] = [|says| says.nose_deg = None, |says| says.east_deg = None];
    for lose in lost {
        let before = flight.says;
        lose(&mut flight.says);
        flight.step();
        assert_ne!(
            map(&flight, LEFT).unwrap().orientation,
            Orientation::Heading
        );
        flight.says = before;
        flight.step();
        assert_eq!(
            map(&flight, LEFT).unwrap().orientation,
            Orientation::Heading
        );
    }
}

/// These hands work on the flight display in this region, until all that is there is on its map.
fn work_in(flight: &mut Flight, region: &Region, acts: &[Act]) {
    step_on(flight, region, LEFT, acts);
    settle(flight, region, &[]);
}

/// The names in the region of the map of the flight display.
fn names(flight: &Flight) -> Vec<String> {
    let marks = flight.layers.on_flight.iter();
    marks.map(|mark| mark.name.as_str().to_owned()).collect()
}

/// It has its own range, and what is there goes with it. Cities, roads and lines of latitude would come with the
/// ground, and the compass has none.
///
/// [2: MAP-189]
#[test]
fn the_card_has_no_intersections() {
    let (mut flight, region) = airport_and_plan();
    let has = |flight: &Flight, name: &str| names(flight).contains(&name.to_owned());
    settle(&mut flight, &region, &[]);
    assert_eq!(names(&flight), Vec::<String>::new());
    for (key, has_fixes) in [(INSET, true), (COMPASS, false), (INSET, true)] {
        work_in(
            &mut flight,
            &region,
            &[TO_THE_MAP, TO_THE_PLACE, key, BACK, BACK],
        );
        assert!(has(&flight, "VOR"));
        assert_eq!(has(&flight, "INT"), has_fixes);
    }
    // The map of the pages stays as it is.
    let is_int = |mark: &crate::map::Mark| mark.name.as_str() == "INT";
    assert!(flight.layers.marks.iter().any(is_int));
    work_in(&mut flight, &region, &[Act::Range(4)]);
    assert!(!has(&flight, "VOR") && has(&flight, "LARGE"));
}

/// The database fails, and the host stops lending what lies on the maps. What the crew flies by is the same as beside
/// a map that works.
///
/// [2: MAP-281 failure]
#[test]
fn a_map_that_fails_takes_nothing_with_it() {
    for key in [INSET, COMPASS] {
        let fly = |fails: bool| {
            let (mut flight, region) = airport_and_plan();
            flight.says = Says {
                nose_deg: Some(3.0),
                east_deg: WEST,
                altitude_ft: Some(5_000.0),
                pitch_deg: Some(2.0),
                ..FLIES
            };
            work_in(&mut flight, &region, &[TO_THE_MAP, TO_THE_PLACE, key]);
            region.fails.set(fails.then_some(NavDbError::Unreadable));
            work_in(&mut flight, &region, &[Act::Range(2)]);
            for _ in 0..50 {
                let layers = (!fails).then_some(&mut *flight.layers);
                let lent = Lent {
                    stored: Some(&mut flight.stored),
                    layers,
                    ..Lent::default()
                };
                flight.now = flight.now.after(STEP);
                let (now, deck, last) = (flight.now, &mut flight.deck, flight.events.last());
                flight.says.hand(flight.at, now, |readings| {
                    let handed = HandedOver::new(last, readings);
                    deck.step_with(now, handed, &[], &region, lent).unwrap();
                });
            }
            shown(&flight, LEFT)
        };
        assert_eq!(fly(true), fly(false));
    }
}

/// [2: MAP-262]
#[test]
fn the_place_of_the_map_lasts_as_long_as_one_display_has_power() {
    let mut flight = Flight::new(&[]);
    let both = [24.0, 24.0];
    let hands = TO_INSET.map(|act| hand(LEFT, act));
    step(&mut flight, None, both, &hands);
    for power in [[24.0, 0.0], [0.0, 24.0], both, both] {
        step(&mut flight, None, power, &[]);
    }
    assert_eq!(room(&flight, LEFT), Some(Room::Inset));
    step(&mut flight, None, [0.0, 0.0], &[]);
    step(&mut flight, None, both, &[]);
    assert_eq!(room(&flight, LEFT), None);
}
