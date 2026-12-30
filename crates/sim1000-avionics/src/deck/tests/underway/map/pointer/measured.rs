// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The crew measures how far it is from one place to another, and in which direction.

use super::*;
use crate::navigation_status::Ahead;
use crate::setup::North;

const ON: Display = Display::MultiFunction;
/// How many pixels a mile has.
const NM: f64 = 174.0 / 25.0;

/// Chooses the option of the page menu that begins or ends it, which is there with this name.
fn choose(flight: &mut Flight, name: &str) {
    flight.work_on(ON, &[Act::Menu]);
    for _ in 0..8 {
        if menu(flight) == Some(name) {
            flight.work_on(ON, &[Act::Enter]);
            return;
        }
        flight.work_on(ON, &[Act::SmallFms(1)]);
    }
    panic!("{name}");
}

fn way(flight: &Flight) -> Ahead {
    pointed(flight, ON).unwrap().way.either()
}

/// Asserts how far the pointer is, in miles, and in which direction, from the north of the displays.
fn assert_way(flight: &Flight, nm: f64, degrees: f64) {
    let way = way(flight);
    let bearing = way.bearing.unwrap().0;
    let off = (way.distance_nm.unwrap() - nm, bearing - degrees);
    assert!(off.0.abs() < 0.02 && off.1.abs() < 0.3, "{way:?}");
}

/// It begins at the aircraft, with that in the middle of the map, and goes on from it while it flies. The key that
/// confirms lets it begin at the pointer.
///
/// [2: MAP-109, MAP-111]
#[test]
fn the_crew_measures_from_the_aircraft_and_from_the_pointer() {
    let mut flight = Flight::new(&[]);
    flight.says.east_deg = Some(0.0);
    flight
        .deck
        .set_variation(crate::flight_plan::Variation(|_| Some(0.0)));
    flight.step();
    choose(&mut flight, "Measure Bearing/Distance");
    let its = pointed(&flight, ON).unwrap();
    assert!(its.measures);
    assert_eq!((its.at, its.from), (its.middle, flight.at));
    flight.work_on(ON, &taps(RIGHT, 20));
    assert_way(&flight, 60.0 / NM, 90.0);
    flight.at = Some(LatLon::new(0.0, 5.0 / 60.0));
    flight.step();
    assert_eq!(pointed(&flight, ON).unwrap().from, flight.at);
    assert_way(&flight, 60.0 / NM - 5.0, 90.0);
    let there = pointed(&flight, ON).unwrap().at;
    flight.work_on(ON, &[Act::Enter]);
    assert_eq!(flight.right().page, "Navigation Map");
    let its = pointed(&flight, ON).unwrap();
    assert_eq!((its.from, its.at), (Some(there), there));
    flight.work_on(ON, &taps(UP, 10));
    assert_way(&flight, 30.0 / NM, 0.0);
    // The aircraft does not matter any more, also while nobody knows where it is.
    flight.at = None;
    flight.step();
    assert_way(&flight, 30.0 / NM, 0.0);
}

/// The bearing is counted from the north that the crew has chosen, at the place from which it is measured.
///
/// [2: MAP-303]
#[test]
fn the_bearing_is_counted_from_the_north_of_the_displays() {
    let mut flight = Flight::new(&[]);
    flight.says.east_deg = Some(10.0);
    let there = |at: LatLon| Some(if at.lon_deg > 0.05 { 20.0 } else { 10.0 });
    flight
        .deck
        .set_variation(crate::flight_plan::Variation(there));
    flight.step();
    flight.work_on(ON, &[Act::PushStick]);
    flight.work_on(ON, &taps(RIGHT, 20));
    assert_way(&flight, 60.0 / NM, 80.0);
    choose(&mut flight, "Measure Bearing/Distance");
    flight.work_on(ON, &taps(RIGHT, 20));
    flight.work_on(ON, &[Act::Enter]);
    flight.work_on(ON, &taps(RIGHT, 20));
    assert_way(&flight, 60.0 / NM, 70.0);
    flight.deck.counted.setup.units.north = North::True;
    flight.step();
    assert_way(&flight, 60.0 / NM, 90.0);
}

/// Without a place of the aircraft there is no way from it, and nothing to begin with.
///
/// [2: MAP-109, MAP-303 invalid]
#[test]
fn there_is_no_way_from_an_aircraft_whose_place_is_lost() {
    let mut flight = Flight::new(&[]);
    flight.says.east_deg = Some(0.0);
    flight.step();
    flight.work_on(ON, &[Act::PushStick]);
    flight.work_on(ON, &taps(RIGHT, 20));
    assert_way(&flight, 60.0 / NM, 90.0);
    flight.says.ground_kt = None;
    flight.at = None;
    (0..10).for_each(|_| flight.step());
    let its = pointed(&flight, ON).unwrap();
    assert_eq!(its.way.either(), Ahead::default());
    // It is still told which place that is.
    assert_off(its.at, [60.0 / NM, 0.0]);
    flight.work_on(ON, &[Act::PushStick]);
    flight.work_on(ON, &[Act::Menu, Act::SmallFms(3)]);
    let offered = flight.right().menu.unwrap();
    assert_ne!(offered.chosen(), Some("Measure Bearing/Distance"));
}

/// A push of the joystick ends it, and so does the option of the menu, which has the name of that meanwhile.
///
/// [2: MAP-112]
#[test]
fn a_push_or_the_menu_ends_it() {
    let mut flight = Flight::new(&[]);
    flight.step();
    choose(&mut flight, "Measure Bearing/Distance");
    flight.work_on(ON, &taps(UP, 10));
    flight.work_on(ON, &[Act::PushStick]);
    assert_eq!(pointed(&flight, ON), None);
    choose(&mut flight, "Measure Bearing/Distance");
    flight.work_on(ON, &taps(UP, 10));
    choose(&mut flight, "Stop Measuring");
    assert_eq!(pointed(&flight, ON), None);
    assert_off(middle(&flight, ON), [0.0; 2]);
    choose(&mut flight, "Measure Bearing/Distance");
    assert!(pointed(&flight, ON).unwrap().measures);
}
