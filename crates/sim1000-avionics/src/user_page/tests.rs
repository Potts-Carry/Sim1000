// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::boxed::Box;
use std::string::String;
use std::vec::Vec;

use avionics_base::navdata::EmptyNavDb;
use avionics_base::readings::{
    Airframe, Display as Report, Message, Position, Quantity, Range, Reading,
};
use avionics_base::step::{Events, HandedOver};
use avionics_base::time::STEP;

use super::*;
use crate::deck::{Deck, Hand};
use crate::flight_plan::FlightPlan;
use crate::minimum_altitude::{Minimum, MinimumOf};
use crate::setup::{NearAirports, North};
use crate::softkeys::Display;
use crate::submenu::Recent;
use crate::unit::Act;

mod cursor_ident;
mod make_failure;
mod offers;

const HERE: LatLon = LatLon::new(39.1, -94.6);
/// Neither the place of the aircraft nor the variation is known.
const NOWHERE: (Here, Option<Degrees>) = (Here { at: None }, None);
const FORMAT: PositionFormat = PositionFormat::Minutes;

/// The page with its waypoints, which the crew works with the aircraft at a place or at none.
struct Tried {
    work: Work,
    points: UserPoints,
    plan: Box<FlightPlan>,
    recent: Recent,
    here: Option<LatLon>,
    is_on_ground: bool,
}

fn ident(name: &str) -> Ident {
    Ident::new(name).unwrap()
}

impl Tried {
    /// The cursor is on, and these waypoints are there.
    fn with(names: &[&str]) -> Self {
        let mut points = UserPoints::default();
        for name in names {
            assert!(points.make(ident(name), LatLon::new(1.0, 2.0)));
        }
        let mut work = Work::default();
        work.push();
        Self {
            work,
            points,
            plan: Box::default(),
            recent: Recent::default(),
            here: Some(HERE),
            is_on_ground: true,
        }
    }

    fn act(&mut self, act: impl FnOnce(&mut Work, &mut Around<'_>)) {
        let mut around = Around {
            points: &mut self.points,
            plan: &mut self.plan,
            active: None,
            recent: &mut self.recent,
            database: &EmptyNavDb,
            here: Here { at: self.here },
            north: North::Magnetic,
            minimum: &mut Minimum::default(),
            minimum_of: &mut MinimumOf::default(),
            storage: &mut Storage::default(),
            airports: NearAirports::default().criteria(),
            by_satellites: true,
        };
        act(&mut self.work, &mut around);
    }

    fn enter(&mut self) {
        let (here, is_on_ground) = (self.here, self.is_on_ground);
        self.act(|work, around| work.enter(around, here, is_on_ground, FORMAT));
    }

    fn large(&mut self, clicks: i8) {
        self.act(|work, around| work.large(clicks, around));
    }

    fn small(&mut self, clicks: i8) {
        self.act(|work, around| work.small(clicks, around, FORMAT));
    }

    fn clear(&mut self) {
        self.work.clear(&self.points);
    }

    /// Enters letters from the first place on, each so many clicks from the one that stands there.
    fn write(&mut self, clicks: &[i8]) {
        for (place, clicks) in clicks.iter().enumerate() {
            if place > 0 {
                self.large(1);
            }
            self.small(*clicks);
        }
    }

    fn page(&self) -> UserPage {
        self.work
            .page(&self.points, Placed::Measured(NOWHERE), false)
    }

    fn chosen(&self) -> Option<String> {
        let point = self.page().point?;
        Some(String::from(point.ident.as_str()))
    }

    fn names(&self) -> Vec<&str> {
        let all = self.points.all().iter();
        all.map(|point| point.ident.as_str()).collect()
    }
}

/// [2: WPT-069] [2: WPT-084 normal] [2: WPT-093]
#[test]
fn an_unknown_name_makes_a_waypoint_where_the_aircraft_is() {
    let mut tried = Tried::with(&[]);
    tried.write(&[1, 2, -1]);
    let entry = tried.page().cursor.unwrap().entry.unwrap();
    assert_eq!((entry.letters, entry.place), (*b"AB9   ", 2));
    tried.enter();
    let made = Question::Make(ident("AB9"));
    assert_eq!(tried.page().question, Some((made, true)));
    assert_eq!(tried.names(), [""; 0]);
    tried.enter();
    let point = tried.page().point.unwrap();
    assert_eq!((point.ident, point.at), (ident("AB9"), HERE));
    assert!(!point.is_temporary);
    assert_eq!(tried.page().question, None);
}

/// [2: WPT-093 limit]
#[test]
fn no_and_the_key_that_takes_back_make_none() {
    let mut tried = Tried::with(&[]);
    tried.write(&[1]);
    tried.enter();
    tried.small(1);
    assert!(matches!(tried.page().question, Some((_, false))));
    tried.large(-1);
    assert!(matches!(tried.page().question, Some((_, true))));
    tried.large(1);
    tried.enter();
    assert!(tried.names().is_empty());

    tried.write(&[1]);
    tried.enter();
    tried.clear();
    assert_eq!(tried.page().question, None);
    assert!(tried.names().is_empty());
}

/// [2: WPT-084 invalid]
#[test]
fn without_a_place_no_waypoint_is_made() {
    let mut tried = Tried::with(&[]);
    tried.here = None;
    tried.write(&[1]);
    tried.enter();
    tried.enter();
    assert!(tried.names().is_empty());
    assert_eq!(tried.chosen(), None);
}

#[test]
fn a_known_name_chooses_and_blanks_are_no_name() {
    let mut tried = Tried::with(&["A", "B"]);
    tried.write(&[2]);
    tried.enter();
    assert_eq!(tried.chosen().as_deref(), Some("B"));
    assert_eq!(tried.page().question, None);
    // Turned back to the blank nothing is asked, and the chosen one stays.
    tried.small(-2);
    tried.enter();
    assert_eq!(tried.page().question, None);
    assert_eq!(tried.chosen().as_deref(), Some("B"));
}

/// [2: WPT-063] [2: WPT-096]
#[test]
fn the_field_temporary_goes_on_and_off() {
    let mut tried = Tried::with(&["A"]);
    tried.large(1);
    // Without a chosen waypoint it does nothing.
    tried.enter();
    assert!(!tried.points.all()[0].is_temporary);
    tried.large(-1);
    tried.write(&[1]);
    tried.enter();
    tried.large(1);
    for is_temporary in [true, false, true] {
        tried.enter();
        assert_eq!(tried.page().point.unwrap().is_temporary, is_temporary);
    }
}

/// [2: WPT-099]
#[test]
fn a_waypoint_can_be_chosen_from_the_list() {
    let mut tried = Tried::with(&["A", "B", "C"]);
    tried.large(3);
    // It is shown while the cursor stands on it, and stays only when it is confirmed.
    assert_eq!(tried.chosen().as_deref(), Some("B"));
    tried.large(-3);
    assert_eq!(tried.chosen(), None);
    tried.large(100);
    assert_eq!(tried.chosen().as_deref(), Some("C"));
    tried.enter();
    assert_eq!(tried.page().cursor.unwrap().field, Field::Name);
    assert_eq!(tried.chosen().as_deref(), Some("C"));
}

#[test]
fn the_key_that_takes_back_asks_and_deletes() {
    let mut tried = Tried::with(&["A", "B", "C"]);
    tried.clear();
    assert_eq!(tried.page().question, None);
    tried.large(100);
    tried.clear();
    let last = Question::Delete(ident("C"));
    assert_eq!(tried.page().question, Some((last, true)));
    tried.enter();
    assert_eq!(tried.names(), ["A", "B"]);
    // The cursor stood on the last one, and there is one less.
    let cursor = tried.page().cursor.unwrap();
    assert_eq!(cursor.field, Field::Listed(1));

    tried.enter();
    tried.clear();
    tried.enter();
    assert_eq!(tried.names(), ["A"]);
    assert_eq!(tried.chosen(), None);
}

/// What is entered goes first, before anything is asked.
#[test]
fn the_key_that_takes_back_ends_an_entry() {
    let mut tried = Tried::with(&["A"]);
    tried.write(&[1]);
    tried.enter();
    tried.write(&[4]);
    tried.clear();
    assert_eq!(tried.page().cursor.unwrap().entry, None);
    assert_eq!(tried.page().question, None);
    assert_eq!(tried.chosen().as_deref(), Some("A"));
}

#[test]
fn the_line_of_the_cursor_is_always_shown() {
    let names = ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J"];
    let mut tried = Tried::with(&names);
    let above = |tried: &Tried| {
        let page = tried.page();
        let first = page.lines[0].unwrap().ident;
        assert_eq!(first.as_str(), names[page.above]);
        page.above
    };
    assert_eq!((above(&tried), tried.page().all), (0, 10));
    tried.large(10);
    assert_eq!(above(&tried), 0);
    tried.large(1);
    assert_eq!(above(&tried), 1);
    assert_eq!(tried.page().lines[LINES - 1].unwrap().ident, ident("J"));
}

fn number<Q: Quantity>(value: f64) -> Reading<Q> {
    Reading::measured(value, Range::new(-200.0, 200.0).unwrap())
}

/// The deck, and the instant of its last step.
struct Whole(Deck, Time);

impl Whole {
    /// One step with this supply of both displays, in which the crew does `act`.
    fn step(&mut self, volts: f64, act: Option<Act>) {
        self.step_told(volts, act, Reading::no_data());
    }

    /// The same, in which the airframe tells whether it stands `on_ground`.
    fn step_told(&mut self, volts: f64, act: Option<Act>, on_ground: Reading<bool>) {
        let now = self.1.after(STEP);
        self.1 = now;
        let airframe = Airframe {
            on_ground,
            ..Airframe::default()
        };
        let place = Position {
            latitude: number(HERE.lat_deg),
            longitude: number(HERE.lon_deg),
            ..Position::default()
        };
        let position = [Message::measured(
            now,
            UnitKind::SatelliteReceiver,
            1,
            place,
        )];
        let displays = [1, 2].map(|which| {
            let report = Report {
                supply: number(volts),
                ..Report::default()
            };
            Message::measured(now, UnitKind::Display, which, report)
        });
        let readings = Readings {
            position: &position,
            displays: &displays,
            airframe: Some(Message::measured(now, UnitKind::Airframe, 1, airframe)),
            ..Readings::NONE
        };
        let hand = act.map(|act| Hand {
            on: Display::MultiFunction,
            act,
        });
        let handed = HandedOver::new(Events::new().last(), &readings);
        self.0
            .step(now, handed, hand.as_slice(), &EmptyNavDb)
            .unwrap();
    }

    fn page(&self) -> Option<UserPage> {
        let display = self.0.multi_function_display()?;
        display.unit.shown().user
    }

    /// Turns the knobs until the page is there.
    fn open(&mut self) -> UserPage {
        self.step(24.0, Some(Act::LargeFms(2)));
        for _ in 0..12 {
            if let Some(page) = self.page() {
                return page;
            }
            self.step(24.0, Some(Act::SmallFms(1)));
        }
        panic!("no knob leads to the page");
    }
}

/// Makes the waypoint that `letter` clicks of the ring name.
fn make(deck: &mut Whole, letter: i8) {
    for act in [Act::SmallFms(letter), Act::Enter, Act::Enter] {
        deck.step(24.0, Some(act));
    }
}

/// [2: WPT-063] [2: WPT-084]
#[test]
fn the_crew_makes_waypoints_which_outlast_the_page_and_some_the_power() {
    let mut deck = Whole(Deck::default(), Time::START);
    assert_eq!(deck.open(), UserPage::default());
    // Without the cursor the knob turns the pages, and ENT does nothing.
    deck.step(24.0, Some(Act::Enter));
    deck.step(24.0, Some(Act::PushFms));
    make(&mut deck, 1);
    make(&mut deck, 1);
    let page = deck.page().unwrap();
    let names: Vec<_> = page
        .lines
        .into_iter()
        .flatten()
        .map(|one| one.ident)
        .collect();
    assert_eq!(names, [ident("A"), ident("B")]);
    assert_eq!(page.point.unwrap().at, HERE);
    for act in [Act::LargeFms(1), Act::Enter] {
        deck.step(24.0, Some(act));
    }
    assert!(deck.page().unwrap().cursor.is_some());

    // Another page and back, and the cursor is gone.
    deck.step(24.0, Some(Act::FlightPlan));
    assert_eq!(deck.page(), None);
    deck.step(24.0, Some(Act::FlightPlan));
    let page = deck.page().unwrap();
    assert_eq!(page.cursor, None);
    assert!(page.all == 2 && page.point.unwrap().is_temporary);

    deck.step(0.0, None);
    deck.step(24.0, None);
    // The page that comes with the power, and the step in which it goes.
    deck.step(24.0, Some(Act::Enter));
    deck.step(24.0, None);
    let page = deck.open();
    assert_eq!((page.all, page.lines[0].unwrap().ident), (1, ident("A")));
}
