// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The data bar of the multi-function display while a plan is flown.

use core::time::Duration;

use super::status_box::east_leg;
use super::*;
use crate::data_bar::{Item, Says as Tells};
use crate::setup::{DataBar, Setup, TimeFormat, TimeSetting};
use crate::setup_page::Field;
use crate::totalizer::Entry;

impl Flight {
    /// What this item says after a step, while the place is measured.
    fn tells(&mut self, item: Item) -> Tells {
        let setup = Setup {
            data_bar: DataBar([item; 4]),
            ..*self.deck.setup()
        };
        self.deck.take_setup(setup);
        self.step();
        let unit = self.deck.multi_function_display().unwrap().unit;
        let [first, ..] = unit.shown().data;
        let datum = first.measured().unwrap();
        assert_eq!(datum.item, item);
        datum.says
    }

    fn seconds(&mut self, item: Item) -> Option<u64> {
        match self.tells(item) {
            Tells::Time(time) | Tells::Clock(time, _) => time.as_ref().map(Duration::as_secs),
            says => panic!("{says:?}"),
        }
    }

    fn number(&mut self, item: Item) -> Option<f64> {
        match self.tells(item) {
            Tells::Direction(degrees) => degrees.map(f64::from),
            Tells::Aside(degrees) => degrees.map(f64::from),
            Tells::Way(it)
            | Tells::Beside(it)
            | Tells::Speed(it)
            | Tells::Fuel(it)
            | Tells::Warmer(it) => it,
            says => panic!("{says:?}"),
        }
    }

    fn is_near(&mut self, item: Item, wanted: f64) {
        let is = self.number(item).unwrap();
        assert!((is - wanted).abs() < 0.02, "{item:?} {is} {wanted}");
    }

    fn lasts(&mut self, item: Item, wanted: u64) {
        let is = self.seconds(item).unwrap();
        assert!(is.abs_diff(wanted) < 2, "{item:?} {is} {wanted}");
    }
}

/// Seven hundredths of a degree before TWO, which are 4.2 miles, at two miles a minute.
///
/// [2: MAP-040, MAP-045, MAP-050]
#[test]
fn the_bar_shows_the_course_and_the_time_of_the_active_leg() {
    let mut flight = east_leg();
    let unit = flight.deck.multi_function_display().unwrap().unit;
    let items = unit.shown().data.map(|it| it.measured().unwrap().item);
    assert_eq!(items.map(Item::name), ["GS", "DTK", "TRK", "ETE"]);
    flight.is_near(Item::DesiredTrack, 90.0);
    flight.lasts(Item::TimeEnroute, 126);
    // It is the course of the leg and not the way to its end.
    flight.at = Some(LatLon::new(0.11, 0.03));
    flight.is_near(Item::DesiredTrack, 90.0);
    // Twice as fast it takes half the time.
    flight.says.ground_kt = Some(240.0);
    flight.lasts(Item::TimeEnroute, 63);
}

/// From there the end of the plan is 10.2 miles away.
///
/// [2: MAP-041, MAP-042, MAP-043, MAP-044, MAP-047, MAP-054, MAP-059]
#[test]
fn it_shows_the_way_to_the_waypoint_and_to_the_end() {
    let mut flight = east_leg();
    let end = Ident::new("BBBB").unwrap();
    assert_eq!(flight.tells(Item::Destination), Tells::Place(Some(end)));
    flight.is_near(Item::Distance, 4.2);
    flight.is_near(Item::DistanceToGo, 10.2);
    flight.lasts(Item::TimeToGo, 306);
    flight.is_near(Item::GroundSpeed, 120.0);
    flight.says.track_deg = Some(97.4);
    flight.is_near(Item::Track, 97.0);
    // Two hundredths of a degree to the north of the course, and as far before the waypoint.
    flight.at = Some(LatLon::new(0.12, 0.08));
    flight.is_near(Item::Bearing, 135.0);
    // Both directions count from magnetic north.
    flight.says.east_deg = Some(5.0);
    flight.is_near(Item::Bearing, 130.0);
    flight.is_near(Item::Track, 92.0);
}

/// [2: MAP-058, MAP-061] [2: MAP-243]
#[test]
fn it_shows_the_angle_to_the_course_and_the_distance_from_it() {
    let mut flight = east_leg();
    for (track, error) in [(90.0, 0.0), (100.0, 10.0), (85.4, -5.0), (270.0, 180.0)] {
        flight.says.track_deg = Some(track);
        flight.is_near(Item::TrackError, error);
    }
    // Across north it stays the small one.
    flight.at = Some(LatLon::new(0.05, 0.0));
    flight.activate(1);
    flight.says.track_deg = Some(4.0);
    flight.is_near(Item::TrackError, 4.0);
    flight.says.track_deg = Some(356.0);
    flight.is_near(Item::TrackError, -4.0);
    // A hundredth of a degree is six tenths of a mile, to the right and to the left of the way to the north.
    for (east, across) in [(0.01, 0.6), (-0.01, -0.6)] {
        flight.at = Some(LatLon::new(0.05, east));
        flight.is_near(Item::CrossTrack, across);
    }
}

/// [2: MAP-046, MAP-052, MAP-053] [2: MAP-243]
#[test]
fn the_fuel_is_that_of_the_totalizer() {
    let mut flight = east_leg();
    flight.says.fuel_flow = Some(10.0);
    flight.deck.counted.fuel.enter(Entry::Set(53.0));
    flight.is_near(Item::FuelOnBoard, 53.0);
    flight.lasts(Item::Endurance, 19_080);
    // To the end it takes 5.1 minutes.
    flight.is_near(Item::FuelOverDestination, 52.15);
    // What is not enough is below zero.
    flight.deck.counted.fuel.enter(Entry::Set(0.5));
    flight.is_near(Item::FuelOverDestination, -0.35);
    // A standing engine needs nothing, and there is no time after which the tanks are empty.
    flight.says.fuel_flow = Some(0.0);
    assert_eq!(flight.seconds(Item::Endurance), None);
    flight.is_near(Item::FuelOverDestination, 0.5);
    // Without the flow the totalizer does not count.
    flight.says.fuel_flow = None;
    for item in [Item::FuelOnBoard, Item::FuelOverDestination] {
        assert_eq!(flight.number(item), None);
    }
    assert_eq!(flight.seconds(Item::Endurance), None);
}

/// Ten seconds before midnight, 126 seconds before the waypoint.
///
/// [2: MAP-049] [2: MAP-243]
#[test]
fn the_arrival_is_told_in_the_form_of_the_clock() {
    let mut flight = east_leg();
    flight.says.utc_s = Some(86_390.0);
    flight.lasts(Item::TimeOfArrival, 116);
    let local = TimeSetting {
        format: TimeFormat::LocalTwentyFour,
        offset_min: -60,
    };
    flight.deck.take_setup(Setup {
        time: local,
        ..Setup::default()
    });
    flight.lasts(Item::TimeOfArrival, 23 * 3_600 + 116);
    let says = flight.tells(Item::TimeOfArrival);
    assert!(matches!(says, Tells::Clock(Some(_), form) if form == local.format));
    flight.says.ground_kt = Some(0.0);
    assert_eq!(flight.seconds(Item::TimeOfArrival), None);
    // Nobody tells the time.
    let mut flight = east_leg();
    assert_eq!(flight.seconds(Item::TimeOfArrival), None);
}

/// [2: MAP-051, MAP-055, MAP-057] [2: MAP-243]
#[test]
fn what_does_not_go_by_the_place_is_there_without_it() {
    let mut flight = east_leg();
    flight.says.mach = Some(0.2);
    flight.says.altitude_ft = Some(1_000.0);
    flight.at = None;
    // At 15 degrees sound has 661.5 knots, and the standard at 1,000 feet is 13 degrees.
    flight.is_near(Item::TrueAirspeed, 132.3);
    flight.is_near(Item::AboveStandard, 1.98);
    let before = flight.seconds(Item::FlightTimer).unwrap();
    for _ in 0..500 {
        flight.step();
    }
    let after = flight.seconds(Item::FlightTimer).unwrap();
    assert_eq!(after - before, 10);
    assert!(matches!(
        flight.tells(Item::Destination),
        Tells::Place(Some(_))
    ));
}

/// [2: MAP-045 invalid] [2: MAP-050 invalid]
#[test]
fn what_is_not_known_of_the_leg_is_not_shown() {
    let ways = [Item::TimeEnroute, Item::TimeToGo, Item::TimeOfArrival];
    let mut flight = east_leg();
    flight.says.utc_s = Some(100.0);
    flight.says.fuel_flow = Some(10.0);
    // It stands, or creeps.
    for knots in [Some(0.0), Some(0.001), None] {
        flight.says.ground_kt = knots;
        for item in [Item::TimeEnroute, Item::TimeToGo] {
            assert_eq!(flight.seconds(item), None, "{item:?} {knots:?}");
        }
        flight.is_near(Item::DesiredTrack, 90.0);
    }
    let by_place = [
        Item::Bearing,
        Item::DesiredTrack,
        Item::Distance,
        Item::DistanceToGo,
        Item::TrackError,
        Item::CrossTrack,
        Item::FuelOverDestination,
    ];
    flight.says.ground_kt = Some(120.0);
    flight.at = None;
    let mut without_a_leg = Flight::new(&[]);
    without_a_leg.says.fuel_flow = Some(10.0);
    without_a_leg.says.east_deg = Some(0.0);
    for flight in [&mut flight, &mut without_a_leg] {
        for item in by_place {
            assert_eq!(flight.number(item), None, "{item:?}");
        }
        for item in ways {
            assert_eq!(flight.seconds(item), None, "{item:?}");
        }
    }
    // A plan without an airport ends at none.
    assert_eq!(without_a_leg.tells(Item::Destination), Tells::Place(None));
}

/// The databases have no such altitudes, and there is no profile to follow.
///
/// [2: MAP-063] [2: MAP-243]
#[test]
fn what_nobody_can_tell_is_never_a_number() {
    let mut flight = east_leg();
    for item in [Item::EnrouteSafeAltitude, Item::MinimumSafeAltitude] {
        assert_eq!(flight.tells(item), Tells::Altitude);
    }
    assert_eq!(flight.tells(Item::VerticalSpeedRequired), Tells::Climb);
}

/// The list goes by the names and has each once, and the field that is chosen is the one that changes.
///
/// [2: MAP-064, MAP-065] [2: MAP-243]
#[test]
fn a_field_is_chosen_from_the_list_on_the_page() {
    let names = Item::ALL.map(Item::name);
    assert!(names.is_sorted_by(|a, b| a < b));
    let mut flight = Flight::new(&[]);
    flight.open_setup();
    let shown = |flight: &Flight| {
        let data = flight.right().data;
        data.map(|it| it.measured().unwrap().item.name())
    };
    let first = ["GS", "DTK", "TRK", "ETE"];
    let [.., last] = Field::OF_THE_BAR;
    flight.go_to(last);
    let chooses = |flight: &Flight| flight.setup_page().cursor.unwrap().chooses;
    assert!(!chooses(&flight));
    flight.set_up(&[Act::SmallFms(3)]);
    assert!(chooses(&flight));
    let DataBar([.., chosen]) = flight.setup_page().setup.data_bar;
    assert_eq!((chosen.name(), shown(&flight)), ("FOD", first));
    // Taken back it is as before.
    flight.set_up(&[Act::Clear]);
    assert!(!chooses(&flight));
    flight.set_up(&[Act::Enter]);
    assert_eq!(shown(&flight), first);
    // The ends of the list are its ends.
    flight.set_up(&[Act::SmallFms(60), Act::Enter]);
    assert_eq!(shown(&flight), ["GS", "DTK", "TRK", "XTK"]);
    flight.go_to(Field::OF_THE_BAR[1]);
    flight.set_up(&[Act::SmallFms(-60), Act::Enter]);
    assert_eq!(shown(&flight), ["GS", "BRG", "TRK", "XTK"]);
    // What another field has can be chosen again.
    flight.go_to(Field::OF_THE_BAR[0]);
    flight.set_up(&[Act::SmallFms(-60), Act::Enter]);
    assert_eq!(shown(&flight), ["BRG", "BRG", "TRK", "XTK"]);
    flight.set_up(&[Act::Softkey(10), Act::Enter]);
    assert_eq!(shown(&flight), first);
}
