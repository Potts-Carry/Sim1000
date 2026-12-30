// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What goes by the reckoned place, and what does not.

use avionics_base::readings::{Bearing, Knots};

use super::*;
use crate::bearings::Pointer;
use crate::data_bar::{Item, Says};
use crate::plan_list::{Line, Stands};
use crate::plan_work::PlanWindow;
use crate::setup::{DataBar, Setup};
use crate::user_points::UserPoints;

/// Flies on to TWO from six miles before it, and how many seconds it takes until the leg behind it is the
/// active one.
fn second_of_passing(receiver: Receiver) -> (u32, Trip) {
    let mut trip = Trip::along(&[&two_points], 2, LatLon::new(1.9, 0.0));
    trip.go(ONE_STEP);
    trip.receiver = receiver;
    let two = trip.goal();
    for second in 0..300 {
        if trip.goal() != two {
            return (second, trip);
        }
        trip.at = trip.at.moved(0.0, TRUE_KT / 3_600.0);
        trip.says.nose_deg = Some(360.0 - TOLD_EAST_DEG);
        trip.go(SECOND);
    }
    panic!("{:?}", trip.ahead());
}

/// The leg to TWO ends where the aircraft is reckoned to pass it, as it does where it is measured, and the way
/// is that to BBBB from then on.
#[test]
fn the_next_leg_follows_a_waypoint_that_is_passed() {
    let (measured, _) = second_of_passing(Receiver::Tells);
    let (reckoned, mut trip) = second_of_passing(Receiver::Empty);
    assert!(measured.abs_diff(reckoned) <= 1, "{measured} {reckoned}");
    let legs = trip.deck.navigation().plan().legs();
    assert_eq!(Some(trip.goal()), legs[3].ends_at().map(|end| end.at));
    trip.go_for(60);
    let Placed::Reckoned(ahead) = trip.ahead() else {
        panic!("{:?}", trip.ahead());
    };
    let left = 120.0 * 60.04 / 60.0 - TRUE_KT / 60.0;
    assert!((ahead.distance_nm.unwrap() - left).abs() < 0.2);
}

/// Everything that goes by the place on both displays says that it is reckoned, and has the value that goes
/// with that place.
#[test]
fn both_displays_say_that_it_is_reckoned() {
    let mut trip = Trip::new();
    trip.says.track_deg = Some(12.0);
    trip.work(ONE_STEP, Display::MultiFunction, &[Act::FlightPlan]);
    trip.work(ONE_STEP, Display::Flight, &[Act::FlightPlan]);
    trip.lose(Receiver::Empty);
    trip.go_for(60);
    let left = trip.deck.flight_display().unwrap().unit.shown();
    let (Placed::Reckoned(track), Placed::Reckoned(speed)) =
        (left.over_ground.track, left.over_ground.speed)
    else {
        panic!("{:?} {:?}", left.over_ground.track, left.over_ground.speed);
    };
    let (Bearing(track), Knots(speed)) = (track.valid().unwrap(), speed.valid().unwrap());
    // The wind is what the track had more than a nose to true north, which shows elsewhere by the magnetic
    // north of the place.
    let here = START.moved(0.0, TRUE_KT / 60.0);
    let ([north, east], air) = (parts(12.0, TRUE_KT), parts(350.0 + east_deg(here), TRUE_KT));
    let [north, east] = [north - TRUE_KT + air[0], east + air[1]];
    assert!((speed - north.hypot(east)).abs() < 0.1, "{speed}");
    let to = east.atan2(north).to_degrees() - east_deg(here);
    assert!((track - to).abs() < 0.1, "{track} {to}");
    let right = trip.deck.multi_function_display().unwrap().unit.shown();
    let data = right.data.map(|datum| match datum {
        Placed::Reckoned(datum) => datum.says,
        Placed::Measured(datum) => panic!("{datum:?}"),
    });
    let Placed::Reckoned(course) = left.course else {
        panic!("{:?}", left.course);
    };
    let Placed::Reckoned(ahead) = left.navigation.ahead else {
        panic!("{:?}", left.navigation);
    };
    assert!(course.degrees.is_some());
    let [there, desired, to, Says::Time(Some(time))] = data else {
        panic!("{data:?}");
    };
    assert_eq!(there, Says::Speed(Some(speed)));
    assert_eq!(desired, Says::Direction(course.degrees));
    assert_eq!(to, Says::Direction(Some(wrap_360(track).round() as u16)));
    let hours = ahead.distance_nm.unwrap() / speed;
    assert!((time.as_secs_f64() - hours * 3_600.0).abs() < 1.0);
    let of_active = |lines: &mut dyn Iterator<Item = Option<Line>>| {
        lines.flatten().find_map(|line| match line {
            Line::Point(point) if point.stands == Stands::Active => Some(point.distance_nm),
            _ => None,
        })
    };
    let wanted = Some(ahead.distance_nm.map(Placed::Reckoned));
    let plan = left.plan().unwrap();
    assert_eq!(of_active(&mut plan.lines.into_iter()), wanted);
    let plan = right.plan.unwrap();
    assert_eq!(of_active(&mut plan.lines.into_iter()), wanted);
}

/// Of the items for the bar, those that go by the place.
///
/// [2: MAP-243]
#[test]
fn the_bar_says_of_each_item_whether_it_is_reckoned() {
    let anywhere = [
        Item::Destination,
        Item::Endurance,
        Item::EnrouteSafeAltitude,
        Item::FlightTimer,
        Item::FuelOnBoard,
        Item::AboveStandard,
        Item::MinimumSafeAltitude,
        Item::TrueAirspeed,
        Item::VerticalSpeedRequired,
    ];
    for item in Item::ALL {
        let mut trip = Trip::new();
        trip.deck.take_setup(Setup {
            data_bar: DataBar([item; 4]),
            ..Setup::default()
        });
        trip.go(ONE_STEP);
        for is_lost in [false, true] {
            if is_lost {
                trip.lose(Receiver::Empty);
                trip.go_for(10);
            }
            let bar = trip
                .deck
                .multi_function_display()
                .unwrap()
                .unit
                .shown()
                .data;
            let expected = is_lost && !anywhere.contains(&item);
            assert_eq!(bar.map(|it| it.is_reckoned()), [expected; 4], "{item:?}");
        }
    }
}

/// Presses the softkeys with these labels on the flight display.
pub(super) fn press(trip: &mut Trip, labels: &[&str]) {
    for label in labels {
        let keys = trip.deck.flight_display().unwrap().unit.shown().softkeys;
        let mut keys = (1..).zip(keys).filter_map(|(slot, key)| Some((slot, key?)));
        let (slot, _) = keys.find(|(_, key)| key.label == *label).unwrap();
        trip.work(ONE_STEP, Display::Flight, &[Act::Softkey(slot)]);
    }
}

/// The pointer to the waypoint shows from the reckoned place, and the wind stays what it was.
#[test]
fn the_pointer_and_the_wind_go_on() {
    let mut trip = Trip::new();
    trip.says.track_deg = Some(12.0);
    press(
        &mut trip,
        &[
            "PFD Opt",
            "Bearing 1",
            "Bearing 1",
            "Bearing 1",
            "Wind",
            "Option 3",
        ],
    );
    let shown = |trip: &Trip| {
        let shown = *trip.deck.flight_display().unwrap().unit.shown();
        (
            shown.stations.pointers[0].unwrap(),
            shown.outside.wind.unwrap().wind.unwrap(),
        )
    };
    let (_, wind) = shown(&trip);
    let measured = wind.measured().unwrap();
    trip.lose(Receiver::Empty);
    trip.says.nose_deg = Some(75.0);
    trip.go_for(60);
    let (pointer, Placed::Reckoned(wind)) = shown(&trip) else {
        panic!("{:?}", shown(&trip));
    };
    let Pointer {
        to, distance_nm, ..
    } = pointer;
    let Placed::Reckoned(ahead) = trip.ahead() else {
        panic!("{:?}", trip.ahead());
    };
    assert_eq!(to, ahead.bearing.map(|bearing| Placed::Reckoned(bearing.0)));
    assert_eq!(distance_nm, ahead.distance_nm.map(Placed::Reckoned));
    assert!(to.is_some() && distance_nm.is_some());
    assert!((wind.speed.0 - measured.speed.0).abs() < 0.01, "{wind:?}");
    let (now, then) = (
        wind.from.0 + east_deg(START),
        measured.from.0 + TOLD_EAST_DEG,
    );
    assert!((now - then).abs() < 0.2, "{now} {then}");
    // The other source has no matter with the place.
    press(&mut trip, &["Wind", "Off"]);
    assert_eq!(
        trip.deck
            .flight_display()
            .unwrap()
            .unit
            .shown()
            .outside
            .wind,
        None
    );
}

/// A leg that the crew begins where the aircraft is begins at the reckoned place.
///
/// [2: MAP-238]
#[test]
fn a_command_goes_by_the_reckoned_place() {
    let direct = |trip: &mut Trip| {
        let leg = trip.deck.navigation().plan().legs()[3].id();
        let direct = avionics_plan::Direct::default();
        let command = PlanCommand::DirectTo { leg, direct };
        let plan = &mut trip.deck.counted.plan;
        plan.carry_out(&command, Here::default())
    };
    let mut trip = Trip::new();
    trip.says.nose_deg = Some(75.0);
    trip.lose(Receiver::Empty);
    trip.go_for(300);
    let across = |trip: &Trip| {
        let Placed::Reckoned(course) = trip.course() else {
            panic!("{:?}", trip.course());
        };
        course.across_nm.unwrap().abs()
    };
    assert!(across(&trip) > 5.0);
    assert!(direct(&mut trip).is_ok());
    trip.go(ONE_STEP);
    assert!(across(&trip) < 0.01);
    // Without any place there is nowhere to begin.
    trip.deck.new_flight();
    trip.go(ONE_STEP);
    assert_eq!(direct(&mut trip), Err(PlanRefusal::NoPosition));
}

/// No waypoint is made where the aircraft only may be, and no way is counted. That to a waypoint which is there is a
/// reckoned one.
///
/// [2: MAP-241]
#[test]
fn nothing_is_stored_or_counted_by_a_reckoned_place() {
    let mut points = UserPoints::default();
    assert!(points.make(Ident::new("B").unwrap(), LatLon::new(1.7, 0.0)));
    let counted = |trip: &Trip| {
        let page = trip.deck.counted.utility.page(None);
        [page.odometer, page.trip]
    };
    let window = |trip: &Trip, on| match on {
        Display::Flight => {
            let shown = trip.deck.flight_display().unwrap().unit.shown();
            shown.plan().unwrap().window
        }
        Display::MultiFunction => {
            let shown = trip.deck.multi_function_display().unwrap().unit.shown();
            shown.plan.unwrap().window
        }
    };
    let both = [Receiver::Tells, Receiver::Empty].map(|receiver| {
        let on_each = |on| (receiver, on);
        Display::ALL.map(on_each)
    });
    for (receiver, on) in both.into_iter().flatten() {
        let mut trip = Trip::new();
        trip.deck.take_user_points(&points);
        trip.lose(Receiver::Empty);
        trip.receiver = receiver;
        trip.work(ONE_STEP, on, &[Act::FlightPlan]);
        if on == Display::MultiFunction {
            trip.work(ONE_STEP, on, &[Act::PushFms]);
        }
        trip.work(ONE_STEP, on, &[Act::SmallFms(3)]);
        let Some(PlanWindow::Entry { way, .. }) = window(&trip, on) else {
            panic!("{:?}", window(&trip, on));
        };
        assert_eq!(way.is_reckoned(), receiver == Receiver::Empty);
        let (Placed::Measured(way) | Placed::Reckoned(way)) = way;
        assert!((way.distance_nm.unwrap() - 30.0).abs() < 0.1);
        trip.work(ONE_STEP, on, &[Act::SmallFms(1)]);
        trip.work(ONE_STEP, on, &[Act::Enter]);
        assert!(matches!(
            window(&trip, on),
            Some(PlanWindow::Question { .. })
        ));
        trip.work(ONE_STEP, on, &[Act::Enter]);
        let made = trip.deck.user_points().all().len() - 1;
        assert_eq!(made, usize::from(receiver == Receiver::Tells));
        let before = counted(&trip);
        trip.go_for(60);
        let has_grown = counted(&trip) != before;
        assert_eq!(has_grown, receiver == Receiver::Tells);
    }
}
