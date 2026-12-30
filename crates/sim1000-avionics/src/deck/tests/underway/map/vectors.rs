// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What looks ahead of the aircraft on the maps: how it is set, and what it needs.

use super::settings::{go_to, list, written_at};
use super::*;
use crate::map::{Line, LookAhead, Room, VectorSetup, Vectors};
use crate::totalizer::Entry;

const ON: Display = Display::MultiFunction;
const ALL: VectorSetup = VectorSetup {
    track: true,
    look: LookAhead::OneMinute,
    altitude: true,
    wind: true,
    fuel: true,
    reserve_min: 45,
};

/// Over the equator to the north against a wind of some twelve knots, in a climb to 6000 feet and in a turn to the
/// right, with fuel for 5.3 hours.
fn flight() -> Flight {
    begun(with_both(&[]))
}

fn begun(mut flight: Flight) -> Flight {
    flight.says = Says {
        nose_deg: Some(350.0),
        east_deg: Some(10.0),
        mach: Some(0.2),
        altitude_ft: Some(5_000.0),
        climb_fpm: Some(500.0),
        turn_deg_s: Some(1.0),
        fuel_flow: Some(10.0),
        ..FLIES
    };
    flight.deck.counted.setup.map.vectors = ALL;
    flight.deck.counted.fuel.enter(Entry::Set(53.0));
    flight.work_on(Display::Flight, &[Act::SelectAltitude(6_000)]);
    flight.step();
    flight
}

fn vectors(flight: &Flight, on: Display) -> Vectors {
    map(flight, on).unwrap().vectors
}

/// Which of them there are: the track, the arc, the wind and the ring.
fn are_there(flight: &Flight, on: Display) -> [bool; 4] {
    let its = vectors(flight, on);
    [
        its.track.is_some(),
        its.altitude.is_some(),
        its.wind.is_some(),
        its.fuel.is_some(),
    ]
}

/// The same on a page after this has become of what the units say.
fn with(change: fn(&mut Says)) -> [bool; 4] {
    let mut flight = flight();
    change(&mut flight.says);
    flight.step();
    are_there(&flight, ON)
}

/// Each has a switch, the track a list of times and the ring a time that is entered in hours and minutes.
///
/// [2: MAP-209] [2: EIS-056, EIS-057]
#[test]
fn they_are_set_in_the_window() {
    let mut flight = with_both(&[]);
    let now = |flight: &Flight| flight.deck.setup().map.vectors;
    assert_eq!(now(&flight), VectorSetup::default());
    flight.work_on(ON, &[Act::Menu, Act::Enter]);
    go_to(&mut flight, "Track Vector");
    let is_at = |flight: &Flight, name: &'static str, what: &str| {
        assert_eq!(written_at(flight), Some((name, what.to_owned())));
    };
    let on = [Act::SmallFms(1), Act::Enter];
    is_at(&flight, "Track Vector", "Off");
    flight.work_on(ON, &on);
    is_at(&flight, "Track Vector", "60 sec");
    flight.work_on(ON, &[Act::SmallFms(1)]);
    let times = ["30 sec", "60 sec", "2 min", "5 min", "10 min", "20 min"].map(String::from);
    assert_eq!(list(&flight), Some((times.into(), "2 min".into())));
    flight.work_on(ON, &[Act::SmallFms(9), Act::Enter]);
    is_at(&flight, "Select ALT Arc", "Off");
    flight.work_on(ON, &on);
    is_at(&flight, "Wind Vector", "Off");
    flight.work_on(ON, &on);
    is_at(&flight, "Fuel Range (RSV)", "Off");
    flight.work_on(ON, &on);
    is_at(&flight, "Fuel Range (RSV)", "0+45");
    // The figures are those of the hours and of the minutes.
    flight.work_on(ON, &[Act::SmallFms(1), Act::LargeFms(1), Act::SmallFms(2)]);
    is_at(&flight, "Fuel Range (RSV)", "1[2]45");
    flight.work_on(ON, &[Act::LargeFms(2), Act::SmallFms(-6), Act::Enter]);
    let all = VectorSetup {
        look: LookAhead::TwentyMinutes,
        reserve_min: 12 * 60 + 49,
        ..ALL
    };
    assert_eq!(now(&flight), all);
    is_at(&flight, "Fuel Range (RSV)", "12+49");
}

/// The longest reserve is a minute less than a day. A higher number becomes that.
///
/// [2: EIS-057 limit]
#[test]
fn the_reserve_is_shorter_than_a_day() {
    for (figures, reserve_min) in [
        ([0, 0, 0, 0], 0),
        ([0, 0, 5, 9], 59),
        ([2, 3, 5, 8], 1_438),
        ([2, 3, 5, 9], 1_439),
        ([2, 4, 0, 0], 1_439),
        ([2, 9, 5, 9], 1_439),
    ] {
        let mut flight = with_both(&[]);
        flight.deck.counted.setup.map.vectors.reserve_min = 0;
        flight.work_on(ON, &[Act::Menu, Act::Enter]);
        go_to(&mut flight, "Fuel Range (RSV)");
        // The first figure begins again after two.
        flight.work_on(ON, &[Act::LargeFms(1), Act::SmallFms(3)]);
        for figure in figures {
            flight.work_on(ON, &[Act::SmallFms(figure), Act::LargeFms(1)]);
        }
        flight.work_on(ON, &[Act::Enter]);
        let set = flight.deck.setup().map.vectors.reserve_min;
        assert_eq!(set, reserve_min, "{figures:?}");
    }
}

/// How far the track goes with the ground beneath it: a place ahead for each of the times.
///
/// [2: MAP-209]
#[test]
fn the_track_is_as_long_as_it_takes() {
    for (look, seconds) in [
        (LookAhead::HalfMinute, 30.0),
        (LookAhead::OneMinute, 60.0),
        (LookAhead::TwoMinutes, 120.0),
        (LookAhead::FiveMinutes, 300.0),
        (LookAhead::TenMinutes, 600.0),
        (LookAhead::TwentyMinutes, 1_200.0),
    ] {
        let mut flight = flight();
        flight.says.turn_deg_s = Some(0.0);
        flight.deck.counted.setup.map.vectors.look = look;
        flight.step();
        for on in Display::ALL {
            let Some(Line::Straight([from, to])) = vectors(&flight, on).track else {
                panic!("{look:?}");
            };
            assert_eq!(from.place(), LatLon::new(0.0, 0.0));
            let (from, to) = (from.place(), to.place());
            assert!(
                (from.distance_nm(to) - seconds / 30.0).abs() < 0.01,
                "{look:?}"
            );
            assert!(from.course_deg(to).abs() < 0.1);
        }
    }
}

/// They go by the way over the ground. Without a place, a track or a speed, and while the aircraft stands, there is none.
///
/// [2: MAP-301] [2: MAP-208, MAP-211, MAP-212, MAP-215, EIS-051 invalid] [2: MAP-301 limit]
#[test]
fn an_aircraft_of_which_nobody_knows_the_way_has_none() {
    assert_eq!(with(|_| {}), [true; 4]);
    assert_eq!(with(|says| says.track_deg = None), [false; 4]);
    assert_eq!(with(|says| says.ground_kt = None), [false; 4]);
    assert_eq!(with(|says| says.ground_kt = Some(0.9)), [false; 4]);
    assert_eq!(with(|says| says.ground_kt = Some(1.0)), [true; 4]);
    // A place that is reckoned does as well, and none at all does not.
    let mut flight = begun(with_both(&[&corner]));
    flight.activate(1);
    if map(&flight, ON).unwrap().room != Room::Whole {
        flight.work_on(ON, &[Act::FlightPlan]);
    }
    flight.at = Some(LatLon::new(1.0, 0.0));
    flight.deck.set_variation(Variation(|_| Some(10.0)));
    flight.step();
    flight.at = None;
    flight.step();
    assert!(flight.deck.is_reckoning());
    let mut lost = Flight::new(&[]);
    lost.at = None;
    lost.work_on(Display::Flight, &TO_INSET);
    let lost = begun(lost);
    for on in Display::ALL {
        let [track, arc, _, ring] = are_there(&flight, on);
        assert!(track && arc && ring);
        assert_eq!(are_there(&lost, on), [false; 4]);
    }
}

/// Nobody knows how a short track bends while the rate of turn is not known. A long one does not bend.
///
/// [2: MAP-301] [2: MAP-210 invalid]
#[test]
fn a_track_that_would_bend_needs_the_rate_of_turn() {
    for (look, is_there) in [
        (LookAhead::HalfMinute, false),
        (LookAhead::OneMinute, false),
        (LookAhead::TwoMinutes, true),
    ] {
        let mut flight = flight();
        flight.deck.counted.setup.map.vectors.look = look;
        flight.says.turn_deg_s = None;
        flight.step();
        let wanted = [is_there, true, true, true];
        assert_eq!(are_there(&flight, ON), wanted, "{look:?}");
    }
}

/// The arc needs the altitude and the vertical speed, and one that brings the aircraft nearer to what is selected.
///
/// [2: MAP-301] [2: MAP-211 invalid] [2: MAP-211 limit]
#[test]
fn the_arc_needs_a_climb_or_a_descent() {
    let without = [true, false, true, true];
    assert_eq!(with(|says| says.altitude_ft = None), without);
    assert_eq!(with(|says| says.climb_fpm = None), without);
    assert_eq!(with(|says| says.climb_fpm = Some(99.0)), without);
    assert_eq!(with(|says| says.climb_fpm = Some(100.0)), [true; 4]);
    assert_eq!(with(|says| says.climb_fpm = Some(-500.0)), without);
    // It is there already.
    assert_eq!(with(|says| says.altitude_ft = Some(6_000.0)), without);
}

/// The ring and the arrow need the way through the air, which the nose, the speed and the temperature tell.
///
/// [2: MAP-302] [2: MAP-212, EIS-050, EIS-054 invalid]
#[test]
fn the_wind_and_the_ring_need_the_way_through_the_air() {
    let without = [true, true, false, false];
    assert_eq!(with(|says| says.nose_deg = None), without);
    assert_eq!(with(|says| says.mach = None), without);
    assert_eq!(with(|says| says.celsius = None), without);
    assert_eq!(with(|says| says.mach = Some(0.0)), without);
}

/// The ring goes by the fuel flow and by what the totalizer has left.
///
/// [2: MAP-302] [2: MAP-215, EIS-051 failure] [2: MAP-215, MAP-216, EIS-053 limit]
#[test]
fn the_ring_needs_fuel_and_an_engine_that_takes_it() {
    let without = [true, true, true, false];
    assert_eq!(with(|says| says.fuel_flow = None), without);
    assert_eq!(with(|says| says.fuel_flow = Some(0.0)), without);
    // It would be farther away than there is a map.
    assert_eq!(with(|says| says.fuel_flow = Some(1.0)), without);
    // Three quarters of an hour are kept back, and a little is used in each step.
    for (gallons, has_more) in [(0.0, None), (7.5, Some(false)), (7.6, Some(true))] {
        let mut flight = flight();
        flight.deck.counted.fuel.enter(Entry::Set(gallons));
        flight.step();
        let ring = vectors(&flight, ON).fuel;
        assert_eq!(
            ring.map(|ring| ring.to_the_reserve.is_some()),
            has_more,
            "{gallons}"
        );
    }
}

/// The ring is on the map of the navigation page and on the inset one. The arrow is on every page but those of a
/// waypoint, and on no map of the flight display. The others are wherever there is a map.
///
/// [2: MAP-302]
#[test]
fn each_map_has_its_own() {
    let mut flight = flight();
    let right = |flight: &Flight| (flight.right().page, are_there(flight, ON));
    assert_eq!(right(&flight), ("Navigation Map", [true; 4]));
    let left = Display::Flight;
    assert_eq!(are_there(&flight, left), [true, true, false, true]);
    // The card of the compass has a map instead of the inset one.
    flight.work_on(left, &[Act::Softkey(2), Act::Softkey(1), Act::Softkey(3)]);
    assert_eq!(map(&flight, left).unwrap().room, crate::map::Room::Compass);
    assert_eq!(are_there(&flight, left), [true, true, false, false]);
    flight.work_on(ON, &[Act::FlightPlan]);
    assert_eq!(
        right(&flight),
        ("Active Flight Plan", [true, true, true, false])
    );
    flight.work_on(ON, &[Act::FlightPlan]);
    flight.work_on(ON, &[Act::LargeFms(1), Act::LargeFms(1)]);
    assert_eq!(
        right(&flight),
        ("Airport Information", [true, true, false, false])
    );
}
