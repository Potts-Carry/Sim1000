// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use core::ops::ControlFlow;
use core::time::Duration;
use std::boxed::Box;
use std::string::{String, ToString};
use std::vec::Vec;

use avionics_base::navdata::{Edition, Ended, Found, Holds, NavDb, NavDbError};
use avionics_base::readings::{
    Display as Report, Message, Quantity, Range, Reading, Readings, UnitKind, Utc,
};
use avionics_base::step::{Events, HandedOver};
use avionics_base::time::Time;

use super::*;
use crate::autopilot::installation::{OF_172S, read};
use crate::checklists::Checklists;
use crate::deck::{Deck, Hand, Screen};
use crate::softkeys::Display;
use crate::softkeys::levels::Look;

const RIGHT: Display = Display::MultiFunction;

fn is<Q: Quantity>(value: f64) -> Reading<Q> {
    Reading::measured(value, Range::new(value - 1.0, value + 1.0).unwrap())
}

/// A database that tells which editions are aboard and nothing else.
struct Aboard(Vec<Edition<'static>>);

impl NavDb for Aboard {
    fn editions(
        &self,
        each: &mut dyn FnMut(&Edition<'_>) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        for edition in &self.0 {
            if each(edition).is_break() {
                break;
            }
        }
        Ok(Found {
            ended: Ended::All,
            left_out: 0,
            covered: true,
        })
    }
}

/// The seconds of these days since 1970.
const TODAY: i64 = 1_606_000_000;
const DAY: i64 = 86_400;

/// An edition that is good for so many more days.
fn good_for(holds: Holds, days: i64) -> Edition<'static> {
    let ends = TODAY.saturating_add(days.saturating_mul(DAY));
    Edition {
        holds,
        coverage: "Everywhere",
        // bounded: a field with this name, not the iterator.
        cycle: "2611",
        effective: "31-DEC-2020",
        effective_utc_s: Some(ends.saturating_sub(28 * DAY)),
        expires: "25-FEB-2021",
        expires_utc_s: Some(ends),
    }
}

/// An aircraft on the ground, whose displays the crew switches on and off.
struct Aircraft {
    deck: Box<Deck>,
    events: Events,
    now: Time,
    database: Aboard,
    checklists: Option<Box<Checklists>>,
    has_bad_checklists: bool,
    /// The supply of the displays, from the left.
    supply: [f64; 2],
}

impl Aircraft {
    /// Before the crew switches the displays on.
    fn cold() -> Self {
        let mut aircraft = Self {
            deck: Box::default(),
            events: Events::new(),
            now: Time::START,
            database: Aboard(Vec::new()),
            checklists: None,
            has_bad_checklists: false,
            supply: [0.0; 2],
        };
        aircraft.step(&[]);
        aircraft
    }

    /// After that.
    fn started() -> Self {
        let mut aircraft = Self::cold();
        aircraft.supply = [28.0; 2];
        aircraft.step(&[]);
        aircraft
    }

    fn step(&mut self, acts: &[Act]) {
        self.now = self.now.after(Duration::from_millis(20));
        let now = self.now;
        let display = |number, supply| {
            let report = Report {
                supply: is(supply),
                ..Report::default()
            };
            Message::measured(now, UnitKind::Display, number, report)
        };
        let [left, right] = self.supply;
        let readings = Readings {
            displays: &[display(1, left), display(2, right)],
            utc: &[Message::measured(
                now,
                UnitKind::SatelliteReceiver,
                1,
                Utc::of(TODAY as f64),
            )],
            ..Readings::default()
        };
        let hands: Vec<Hand> = acts
            .iter()
            .map(|act| Hand {
                on: RIGHT,
                act: *act,
            })
            .collect();
        let handed = HandedOver::new(self.events.last(), &readings);
        let lent = Lent {
            checklists: self.checklists.as_deref(),
            has_bad_checklists: self.has_bad_checklists,
            ..Lent::default()
        };
        let went = self
            .deck
            .step_with(now, handed, &hands, &self.database, lent);
        went.unwrap();
    }

    fn page(&self) -> Option<&StartPage> {
        match self.deck.screen(RIGHT)? {
            Screen::Start(running) => Some(running.unit),
            _ => None,
        }
    }

    fn line(&self, about: About) -> (String, bool) {
        let lines = self.page().unwrap().lines;
        let line = lines.into_iter().find(|line| line.about == about).unwrap();
        (line.says.to_string(), line.is_out)
    }
}

fn says(words: &str) -> (String, bool) {
    (words.into(), false)
}

/// [2: DBM-053] [2: SYS-071]
#[test]
fn it_stays_until_the_crew_has_read_it() {
    for key in [Act::Enter, Act::Softkey(12)] {
        let mut aircraft = Aircraft::started();
        for act in [
            Act::Clear,
            Act::Menu,
            Act::FlightPlan,
            Act::PushFms,
            Act::LargeFms(1),
            Act::Softkey(11),
            Act::Softkey(1),
        ] {
            aircraft.step(&[act]);
            assert!(aircraft.page().is_some(), "{act:?} ends it");
            assert_eq!(aircraft.deck.multi_function_display(), None);
        }
        aircraft.step(&[key]);
        aircraft.step(&[]);
        assert_eq!(aircraft.page(), None);
        // What was done before is not done behind it.
        let shown = aircraft.deck.multi_function_display().unwrap().unit.shown();
        assert_eq!(shown.title, "Navigation Map");
    }
}

/// The hand that comes in the step in which the pages open was meant for the page before.
///
/// [2: DBM-053]
#[test]
fn a_second_key_at_once_does_nothing() {
    let mut aircraft = Aircraft::started();
    aircraft.step(&[Act::Enter]);
    // The first click of the knob alone only opens the window with the groups.
    aircraft.step(&[Act::LargeFms(3)]);
    let title = |aircraft: &Aircraft| {
        let running = aircraft.deck.multi_function_display().unwrap();
        running.unit.shown().title
    };
    assert_eq!(title(&aircraft), "Navigation Map");
    aircraft.step(&[Act::LargeFms(3)]);
    assert_ne!(title(&aircraft), "Navigation Map");
}

/// [2: DBM-085]
#[test]
fn it_comes_each_time_the_display_was_dark_and_only_then() {
    let mut aircraft = Aircraft::started();
    aircraft.step(&[Act::Enter]);
    aircraft.step(&[]);
    assert_eq!(aircraft.page(), None);
    aircraft.supply = [28.0, 0.0];
    aircraft.step(&[]);
    assert_eq!(aircraft.deck.screen(RIGHT), None);
    aircraft.supply = [28.0; 2];
    aircraft.step(&[]);
    assert!(aircraft.page().is_some());
    // The other one alone was dark.
    aircraft.step(&[Act::Enter]);
    aircraft.supply = [0.0, 28.0];
    aircraft.step(&[]);
    aircraft.supply = [28.0; 2];
    aircraft.step(&[]);
    assert_eq!(aircraft.page(), None);

    let mut on = Aircraft {
        deck: Box::default(),
        supply: [28.0; 2],
        ..Aircraft::cold()
    };
    on.step(&[]);
    assert_eq!(on.page(), None);
    assert!(on.deck.multi_function_display().is_some());
}

/// The flight instruments are more needed. Behind them nobody has read the page.
///
/// [2: DBM-085]
#[test]
fn in_reversion_it_waits_behind_the_instruments() {
    let mut aircraft = Aircraft::started();
    aircraft.supply = [0.0, 28.0];
    aircraft.step(&[]);
    assert!(matches!(
        aircraft.deck.screen(RIGHT),
        Some(Screen::Flight(_))
    ));
    aircraft.step(&[Act::Enter]);
    aircraft.supply = [28.0; 2];
    aircraft.step(&[]);
    assert!(aircraft.page().is_some());
}

/// [2: DBM-003] [2: DBM-004] [2: DBM-007] [2: DBM-008] [2: DBM-010]
#[test]
fn each_database_says_how_long_it_is_good() {
    let mut aircraft = Aircraft::started();
    let databases = [
        About::Basemap,
        About::Taxiways,
        About::Terrain,
        About::Obstacles,
        About::Navigation,
        About::Directory,
        About::TerminalCharts,
        About::Charts,
    ];
    for about in databases {
        assert_eq!(aircraft.line(about), says(NONE), "{about:?}");
    }
    let terrain = Edition {
        holds: Holds::Terrain,
        // bounded: a field with this name, not the iterator.
        cycle: "3.00",
        ..Edition::default()
    };
    aircraft.database.0 = [
        good_for(Holds::Navigation, -1),
        good_for(Holds::Obstacles, 1),
        good_for(Holds::Charts, 20),
        terrain,
        good_for(Holds::Directory, 28),
        // It is not good yet.
        good_for(Holds::Taxiways, 29),
    ]
    .to_vec();
    aircraft.step(&[]);
    let expires = "Expires 25-FEB-2021";
    assert_eq!(aircraft.line(About::Navigation), (expires.into(), true));
    assert_eq!(aircraft.line(About::Obstacles), says(expires));
    assert_eq!(aircraft.line(About::Directory), says(expires));
    assert_eq!(aircraft.line(About::Taxiways), (expires.into(), true));
    assert_eq!(aircraft.line(About::Charts), says("Date: 31-DEC-2020"));
    assert_eq!(aircraft.line(About::Terrain), says("3.00"));
    assert_eq!(aircraft.line(About::Basemap), says(NONE));
    // Nobody tells how long that is good.
    aircraft.database.0 = [Edition {
        holds: Holds::TerminalCharts,
        // bounded: a field with this name, not the iterator.
        cycle: "2611",
        ..Edition::default()
    }]
    .to_vec();
    aircraft.step(&[]);
    assert_eq!(aircraft.line(About::TerminalCharts), says(NONE));
}

/// [2: DBM-007] [2: DBM-008]
#[test]
fn the_aircraft_and_the_profile_of_the_crew_are_there() {
    let aircraft = Aircraft::started();
    let version = std::format!("System {}", env!("CARGO_PKG_VERSION"));
    assert_eq!(aircraft.line(About::Aircraft), says(&version));
    assert_eq!(aircraft.line(About::Crew), says("DEFAULT PROFILE"));
    let order = aircraft.page().unwrap().lines.map(|line| line.about);
    assert_eq!(order, About::ALL);
}

/// [2: ADD-256]
#[test]
fn the_file_with_the_checklists_has_its_name_or_says_what_is_wrong() {
    let mut aircraft = Aircraft::started();
    assert_eq!(aircraft.line(About::Checklists), says("N/A"));
    aircraft.has_bad_checklists = true;
    aircraft.step(&[]);
    assert_eq!(aircraft.line(About::Checklists), says("Invalid"));
    aircraft.has_bad_checklists = false;
    let lists = || Checklists::read("[Before]\n= Start\nBrakes | Set").unwrap();
    for (lists, name) in [
        (lists(), AVAILABLE),
        (lists().from_file("chklist"), "chklist"),
        (
            lists().from_file("Prüfliste für das Flugzeug im Hangar"),
            "Prüfliste für das Flugzeug im Ha",
        ),
    ] {
        aircraft.checklists = Some(Box::new(lists));
        aircraft.step(&[]);
        assert_eq!(aircraft.line(About::Checklists), says(name));
    }
    aircraft.step(&[Act::Enter]);
    aircraft.checklists = None;
    aircraft.step(&[]);
    let shown = aircraft.deck.multi_function_display().unwrap().unit.shown();
    let mut keys = shown.softkeys.iter().flatten();
    let key = keys.find(|key| key.label == "Checklist").unwrap();
    assert_eq!(key.look, Look::Subdued);
}

/// [2: ESP-006]
#[test]
fn an_aircraft_that_is_kept_away_from_its_limits_says_so() {
    let mut aircraft = Aircraft::started();
    assert!(!aircraft.page().unwrap().is_protected);
    let fitted = read(OF_172S).unwrap().installation.checked().unwrap();
    aircraft.deck.install_autopilot(fitted);
    aircraft.step(&[]);
    assert!(aircraft.page().unwrap().is_protected);
}
