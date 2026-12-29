// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The north from which both displays count, with what goes on as before under it.

use super::super::compass::select_gps_bearing_one;
use super::*;
use crate::direct_to::{Cursor, DirectWindow};
use crate::flight_display::FlightDisplay;
use crate::flight_plan::Variation;
use crate::multi_function_display::Datum;
use crate::navigation_source::Source;
use crate::navigation_status::Leg as Flown;
use crate::radios::Which;
use crate::setup::North;

/// Magnetic north lies ten degrees to the west.
const WEST: Option<f64> = Some(-10.0);

fn left(flight: &Flight) -> FlightDisplay {
    *flight.deck.flight_display().unwrap().unit.shown()
}

/// Flies due north over the equator, with the nose at 20 and the bug at 100 degrees from magnetic north.
fn northward() -> Flight {
    let mut flight = Flight::new(&[&two_points]);
    flight.deck.set_variation(Variation(|_| WEST));
    flight.says = Says {
        nose_deg: Some(20.0),
        east_deg: WEST,
        ..FLIES
    };
    flight.activate(1);
    let radio = [1, 2].map(|nav| Act::SelectCourse { nav, degrees: 200 });
    flight.work(&[Act::SelectHeading(100), radio[0], radio[1]]);
    flight
}

fn from(flight: &mut Flight, north: North) {
    let mut setup = *flight.deck.setup();
    setup.units.north = north;
    flight.deck.take_setup(setup);
    flight.step();
}

/// Heading, selected heading, track and course of the compass, and the bearing of the next waypoint.
fn compass(flight: &Flight) -> [Option<f64>; 5] {
    let shown = left(flight);
    let track = shown.track.measured().unwrap();
    let course = shown.course.measured().unwrap().degrees;
    let bearing = shown.navigation.ahead.measured().unwrap().bearing;
    let all = [
        shown.heading.valid().map(|to| to.0),
        shown.selected_heading.map(f64::from),
        track.valid().map(|to| to.0),
        course.map(f64::from),
        bearing.map(|to| to.0),
    ];
    // A whole turn is north too.
    all.map(|to| to.map(|to| to.round() % 360.0))
}

/// Desired track and track of the data bar.
fn data_bar(flight: &Flight) -> [Option<f64>; 2] {
    let [_, desired, track, _] = flight.right().data.measured().unwrap();
    let (Datum::DesiredTrack(desired), Datum::Track(track)) = (desired, track) else {
        panic!("{desired:?} {track:?}");
    };
    let track = track.valid().map(|to| to.0.round());
    [desired.map(f64::from), track].map(|to| to.map(|to| to % 360.0))
}

/// The courses of the plan on the flight display, which has room for two of them, and on the other one.
fn lists(flight: &Flight) -> [Vec<u16>; 2] {
    let courses = |lines: &[Option<Line>]| {
        let lines = lines.iter().flatten();
        let courses = lines.filter_map(|line| match line {
            Line::Point(point) => point.course,
            _ => None,
        });
        courses.collect::<Vec<_>>()
    };
    [
        courses(&left(flight).plan().unwrap().lines),
        courses(&flight.right().plan.unwrap().lines),
    ]
}

/// [2: SYS-448]
#[test]
fn both_displays_count_every_direction_from_the_north_that_is_set() {
    let mut flight = northward();
    for on in Display::ALL {
        flight.work_on(on, &[Act::FlightPlan]);
    }
    let some = |all: [f64; 5]| all.map(Some);
    assert_eq!(compass(&flight), some([20.0, 100.0, 10.0, 10.0, 10.0]));
    assert_eq!(data_bar(&flight), [Some(10.0); 2]);
    assert_eq!(lists(&flight), [2, 3].map(|all| std::vec![10; all]));
    from(&mut flight, North::True);
    assert_eq!(compass(&flight), some([10.0, 90.0, 0.0, 0.0, 0.0]));
    assert_eq!(data_bar(&flight), [Some(0.0); 2]);
    assert_eq!(lists(&flight), [2, 3].map(|all| std::vec![360; all]));
    from(&mut flight, North::Magnetic);
    assert_eq!(compass(&flight), some([20.0, 100.0, 10.0, 10.0, 10.0]));
}

/// The pointer to the next waypoint, which lies due north.
///
/// [2: SYS-448]
#[test]
fn the_pointer_to_a_waypoint_goes_with_the_compass() {
    let mut flight = northward();
    select_gps_bearing_one(&mut flight);
    let points = |flight: &Flight| {
        let pointer = left(flight).bearings[0].unwrap();
        let to = pointer.to.unwrap().measured().unwrap();
        wrap_360(to).round() % 360.0
    };
    assert_eq!(points(&flight), 10.0);
    from(&mut flight, North::True);
    assert_eq!(points(&flight), 0.0);
}

/// The compass and what the crew selects by it go by magnetic north. The ways over the ground do not.
///
/// [2: SYS-449 invalid]
#[test]
fn without_the_variation_only_the_directions_that_need_it_are_gone() {
    let mut flight = northward();
    from(&mut flight, North::True);
    flight.says.east_deg = None;
    flight.step();
    let zero = Some(0.0);
    assert_eq!(compass(&flight), [None, None, zero, zero, zero]);
    assert_eq!(data_bar(&flight), [zero; 2]);
    from(&mut flight, North::Magnetic);
    let known = [Some(20.0), Some(100.0), None, None, None];
    assert_eq!(compass(&flight), known);
}

/// The figures of the bug and of a radio count as they are shown, click by click, and stay where they were
/// when the crew goes back.
///
/// [2: SYS-448]
#[test]
fn what_is_selected_stays_where_it_is() {
    let mut flight = northward();
    flight.work(&[Act::Softkey(6)]);
    let shown = |flight: &Flight| {
        let shown = left(flight);
        let course = shown.course.measured().unwrap();
        assert_eq!(course.source, Source::Radio(Which::First));
        (shown.selected_heading, course.degrees)
    };
    assert_eq!(shown(&flight), (Some(100), Some(200)));
    from(&mut flight, North::True);
    assert_eq!(shown(&flight), (Some(90), Some(190)));
    flight.work(&[Act::SelectedHeading(2), Act::SelectedCourse(-1)]);
    assert_eq!(shown(&flight), (Some(92), Some(189)));
    // The present heading, and a simulator that tells its dial: that one goes by magnetic north.
    flight.work(&[Act::PushHeading]);
    assert_eq!(shown(&flight).0, Some(10));
    flight.work(&[Act::SelectHeading(50)]);
    assert_eq!(shown(&flight).0, Some(40));
    flight.says.east_deg = None;
    flight.step();
    assert_eq!(shown(&flight), (None, None));
    from(&mut flight, North::Magnetic);
    assert_eq!(shown(&flight), (Some(50), Some(199)));
}

/// The course that the crew selects along the plan is that of the waypoint, whose variation can be another.
#[test]
fn a_course_that_is_selected_along_the_plan_is_shown_from_either_north() {
    let mut flight = northward();
    flight.deck.set_variation(Variation(|_| Some(-4.0)));
    flight.deck.counted.plan.press();
    flight.step();
    let course = |flight: &Flight| {
        let shown = left(flight);
        let degrees = shown.course.measured().unwrap().degrees.unwrap();
        let Some(Flown::Selected(along, _)) = shown.navigation.leg else {
            panic!("{:?}", shown.navigation.leg);
        };
        assert_eq!(degrees, along);
        degrees
    };
    let magnetic = course(&flight);
    from(&mut flight, North::True);
    assert_eq!(course(&flight), magnetic - 4);
    flight.work(&[Act::SelectedCourse(1)]);
    assert_eq!(course(&flight), magnetic - 3);
    from(&mut flight, North::Magnetic);
    assert_eq!(course(&flight), magnetic + 1);
}

/// A course that is entered counts as the one that was shown before it.
#[test]
fn a_direct_course_is_entered_from_the_north_that_is_set() {
    let window = |flight: &Flight, on| -> DirectWindow {
        match on {
            Display::Flight => *left(flight).direct().unwrap(),
            Display::MultiFunction => flight.right().direct.unwrap(),
        }
    };
    for (north, straight, true_deg) in [(North::Magnetic, 10, 100.0), (North::True, 360, 60.0)] {
        for on in Display::ALL {
            let mut flight = northward();
            from(&mut flight, north);
            flight.work_on(on, &[Act::DirectTo]);
            assert_eq!(window(&flight, on).straight, Some(straight));
            while window(&flight, on).cursor != Cursor::Course {
                flight.work_on(on, &[Act::LargeFms(1)]);
            }
            // Another first figure: 110 of 010, and 060 of 360.
            flight.work_on(on, &[Act::SmallFms(1), Act::Enter, Act::Enter]);
            let active = flight.deck.navigation().active().unwrap();
            let course = active.direct().unwrap().course_deg.unwrap();
            assert!(
                (course - true_deg).abs() < 1e-9,
                "{north:?} {on:?} {course}"
            );
        }
    }
}

/// Which north the displays count from is no matter of the flight: the same steps lead to the same place, and
/// the same is asked of the radios and the transponder.
#[test]
fn the_flight_is_the_same_with_either_north() {
    let [magnetic, by_true] = [North::Magnetic, North::True].map(|north| {
        let mut flight = northward();
        from(&mut flight, north);
        flight.fly(1.0);
        let mut deck = flight.deck;
        deck.take_setup(Setup::default());
        assert!(deck.asks().next().is_none() && deck.squawks().is_none());
        (deck.counted.plan.clone(), flight.at)
    });
    assert!(magnetic == by_true);
}
