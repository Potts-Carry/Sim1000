// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew hears of when the flight comes to its end.

use avionics_plan::Direct;

use super::held::approaches;
use super::*;
use crate::arrival::Arrival;
use crate::messages::Came;
use crate::setup::{ArrivalAlert, Setup};
use crate::setup_page::Field;
use crate::system_messages::About;

const ALERTS: Act = Act::Softkey(12);
/// So many steps are a second.
const SECOND: usize = 50;

fn wanted(is_on: bool, tenths_nm: u16) -> Setup {
    Setup {
        arrival: ArrivalAlert { is_on, tenths_nm },
        ..Setup::default()
    }
}

/// To the north from the equator along the plan, with this alert and with the window of the messages open.
fn flight(changes: &[Change<'_>], arrival: Setup) -> Flight {
    let mut flight = Flight::new(changes);
    flight.deck.take_setup(arrival);
    flight.activate(1);
    flight.work(&[ALERTS]);
    flight
}

impl Flight {
    /// The aircraft is so far north of the equator for a step.
    fn is_at(&mut self, nm: f64) {
        self.at = Some(LatLon::new(0.0, 0.0).moved(0.0, nm));
        self.step();
    }

    /// The end of the flight that the message names.
    fn message(&self) -> Option<String> {
        let window = self.deck.flight_display().unwrap().unit.shown().alerts();
        let mut all = window.unwrap().all();
        all.find_map(|came| match came {
            Came::System(message) if message.about == About::Arrival => {
                message.waypoint.map(|is| is.as_str().to_owned())
            }
            _ => None,
        })
    }

    fn box_says(&self) -> Option<Arrival> {
        let shown = self.deck.flight_display().unwrap().unit.shown();
        shown.navigation.arrival
    }

    fn calls(&self) -> bool {
        let shown = self.deck.flight_display().unwrap().unit.shown();
        shown.softkeys[11].unwrap().label == "Message"
    }

    fn wait(&mut self, seconds: usize) {
        for _ in 0..seconds.wrapping_mul(SECOND) {
            self.step();
        }
    }
}

/// The plan goes six miles to the north, and from there twelve to the east.
///
/// [2: FPL-167] [2: FPL-229]
#[test]
fn the_message_names_the_last_waypoint_once_the_way_to_it_is_as_long_as_set() {
    let mut flight = flight(&[&corner], wanted(true, 150));
    // From the equator the way is 18 miles.
    flight.is_at(2.9);
    assert_eq!((flight.message(), flight.box_says()), (None, None));
    flight.is_at(3.1);
    assert_eq!(flight.message().as_deref(), Some("BBBB"));
    assert_eq!(flight.goal(), "ONE");
    assert!(flight.calls());
    // The box says so for ten seconds, and the message waits for the crew.
    flight.step();
    assert_eq!(flight.box_says(), Some(Arrival::Reached));
    flight.wait(9);
    assert_eq!(flight.box_says(), Some(Arrival::Reached));
    flight.wait(2);
    assert_eq!(flight.box_says(), None);
    assert!(flight.calls());
    // Read, it stays as long as the window is open, and leaves with its cause.
    flight.work(&[ALERTS]);
    assert!(!flight.calls());
    flight.work(&[ALERTS]);
    flight.is_at(2.0);
    flight.work(&[ALERTS]);
    assert_eq!(flight.message(), None);
    // Reached again it is news.
    flight.is_at(3.2);
    assert_eq!(flight.message().as_deref(), Some("BBBB"));
    assert!(flight.calls());
}

/// [2: FPL-167 limit] [2: FPL-229]
#[test]
fn another_end_of_the_flight_is_reached_anew() {
    let mut flight = flight(&[&two_points], wanted(true, 999));
    // The end is 240 miles from the equator.
    flight.activate(3);
    flight.is_at(139.5);
    assert_eq!(flight.message(), None);
    flight.is_at(140.5);
    assert_eq!(flight.message().as_deref(), Some("BBBB"));
    flight.work(&[ALERTS]);
    assert!(!flight.calls());
    // Direct to a point outside the plan, which ends the flight then.
    let point = fix("SIDE", 2.5);
    let direct = Direct::default();
    let here = Here { at: flight.at };
    let plan = &mut flight.deck.counted.plan;
    plan.command_at(&PlanCommand::DirectToPoint { point, direct }, here);
    flight.step();
    assert_eq!(flight.message().as_deref(), Some("SIDE"));
    assert!(flight.calls());
    // Without a leg there is no end.
    flight.work(&[ALERTS]);
    flight.deck.counted.plan.clear();
    flight.step();
    flight.work(&[ALERTS]);
    flight.work(&[ALERTS]);
    assert_eq!(flight.message(), None);
}

/// At 120 knots ten seconds are a third of a mile.
///
/// [2: FPL-168]
#[test]
fn without_the_alert_the_box_alone_says_so_ten_seconds_before_the_end() {
    let mut flight = flight(&[&corner], wanted(false, 150));
    flight.is_at(5.9);
    assert_eq!((flight.message(), flight.box_says()), (None, None));
    flight.activate(3);
    let end = LatLon::new(0.1, 0.2);
    for (nm, says) in [
        (0.36, None),
        (0.32, Some(Arrival::Near)),
        (0.02, Some(Arrival::Near)),
    ] {
        flight.at = Some(end.moved(270.0, nm));
        flight.step();
        assert_eq!((flight.message(), flight.box_says()), (None, says), "{nm}");
    }
    // An aircraft that stands does not arrive, and neither does one whose place is not known.
    flight.says.ground_kt = Some(0.0);
    flight.step();
    assert_eq!(flight.box_says(), None);
    flight.says.ground_kt = Some(120.0);
    flight.at = None;
    flight.step();
    assert_eq!(flight.box_says(), None);
    assert!(!flight.calls());
}

/// [2: FPL-166]
#[test]
fn the_alert_is_switched_and_its_distance_entered_on_the_page() {
    let mut flight = Flight::new(&[]);
    flight.open_setup();
    let set = |flight: &Flight| flight.deck.setup().arrival;
    let first = set(&flight);
    assert_eq!((first.is_on, first.tenths_nm), (true, 10));
    // A switch needs no key that confirms.
    flight.go_to(Field::ArrivalAlert);
    flight.set_up(&[Act::SmallFms(-1)]);
    assert!(!set(&flight).is_on);
    flight.set_up(&[Act::SmallFms(1)]);
    assert!(set(&flight).is_on);
    // 01.0 becomes 99.9, figure by figure.
    flight.go_to(Field::ArrivalDistance);
    let next = Act::LargeFms(1);
    flight.set_up(&[Act::SmallFms(-1), next, Act::SmallFms(-2), next]);
    flight.set_up(&[Act::SmallFms(-1)]);
    let entry = flight.setup_page().cursor.unwrap().entry.unwrap();
    assert_eq!(entry.letters().collect::<String>(), "999");
    assert_eq!(set(&flight).tenths_nm, 10);
    flight.set_up(&[Act::Enter]);
    assert_eq!(set(&flight).tenths_nm, 999);
    assert_eq!(flight.field(), Some(Field::ArrivalDistance));
}

/// The missed approach behind the landing is flown only when the crew cannot land. The points are six miles apart, and
/// that of the landing is the second.
///
/// [2: FPL-229]
#[test]
fn before_a_missed_approach_the_flight_ends_at_the_landing() {
    let mut flight = flight(&[&approaches], wanted(true, 50));
    assert_eq!(flight.goal(), "FAF");
    flight.is_at(6.8);
    assert_eq!(flight.message(), None);
    flight.is_at(7.2);
    assert_eq!(flight.message().as_deref(), Some("MAP"));
    // On the missed approach it ends where that does.
    flight.activate(3);
    assert_eq!(flight.goal(), "MISS");
    flight.is_at(12.8);
    flight.is_at(13.2);
    assert_eq!(flight.message().as_deref(), Some("MISS"));
}

/// Where the aircraft is again it was all the time, for all that is known.
///
/// [2: FPL-229 invalid]
#[test]
fn a_position_that_is_lost_for_a_while_says_nothing_new() {
    let mut flight = flight(&[&corner], wanted(true, 150));
    // Without a nose nothing is reckoned from the place before.
    flight.says.nose_deg = None;
    flight.is_at(3.1);
    assert!(flight.calls());
    flight.work(&[ALERTS]);
    let lose = |flight: &mut Flight| {
        flight.at = None;
        flight.wait(1);
        assert!(!flight.deck.is_reckoning());
    };
    for _ in 0..2 {
        lose(&mut flight);
        assert!(!flight.calls());
        flight.is_at(3.1);
        assert!(!flight.calls());
    }
    // Lost while it was far it is reached when it is found near.
    flight.is_at(2.0);
    lose(&mut flight);
    flight.is_at(3.1);
    assert!(flight.calls());
}
