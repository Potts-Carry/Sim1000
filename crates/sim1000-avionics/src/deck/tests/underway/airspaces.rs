// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The airspaces around the aircraft, with the deck: the messages, and the page with its knob, its softkeys and its menu.

use avionics_base::navdata::{AirspaceClass, Limit};

use super::direct_to::Crew;
use super::*;
use crate::messages::Came;
use crate::nearest::Nobody;
use crate::nearest::airspaces::Proximity;
use crate::nearest::airspaces::tests::{Sky, Space, space};
use crate::nearest_page::airspaces::{AirspaceCursor, AirspacesPage};
use crate::setup::{AirspaceKind, Setup};
use crate::softkeys::levels::Look;
use crate::system_messages::About;

/// The softkeys of the page, and that of the messages on the flight display.
const ALERTS: Act = Act::Softkey(7);
const FREQ: Act = Act::Softkey(8);
const MESSAGES: Act = Act::Softkey(12);
/// So many steps are a second.
const SECOND: usize = 50;
const TITLE: &str = "Nearest Airspaces";

/// A crew that flies to the north from the equator among these.
fn among(all: impl IntoIterator<Item = Space>) -> Crew {
    let mut crew = Crew::with(Display::MultiFunction, &[]);
    crew.database = Box::new(Sky::of(all));
    crew
}

impl Crew {
    fn hears_of(&mut self, kinds: &[AirspaceKind]) {
        let mut setup = Setup::default();
        for kind in kinds {
            setup.airspaces.switch(*kind, true);
        }
        self.flight.deck.take_setup(setup);
    }

    /// Goes on for so long, so far to the north of the equator.
    fn stays_at(&mut self, north_nm: f64, seconds: usize) {
        self.flight.at = Some(LatLon::default().moved(0.0, north_nm));
        for _ in 0..seconds.wrapping_mul(SECOND) {
            self.work(&[]);
        }
    }

    /// The messages about airspaces in the window, which is opened and closed for that.
    fn is_told_of(&mut self) -> Vec<Proximity> {
        self.work_on(Display::Flight, &[MESSAGES]);
        let window = self
            .flight
            .deck
            .flight_display()
            .unwrap()
            .unit
            .shown()
            .alerts();
        let all = window.unwrap().all().filter_map(|came| match came {
            Came::System(message) => match message.about {
                About::Airspace(proximity) => Some(proximity),
                _ => None,
            },
            _ => None,
        });
        let all = all.collect();
        self.work_on(Display::Flight, &[MESSAGES]);
        all
    }

    fn is_called(&self) -> bool {
        let shown = self.flight.deck.flight_display().unwrap().unit.shown();
        shown.softkeys[11].unwrap().label == "Message"
    }

    /// Goes to the page from the first one of all.
    fn open_airspaces(&mut self) {
        self.work(&[]);
        for _ in 0..12 {
            if self.page().title == "Nearest Airports" {
                break;
            }
            self.work(&[Act::LargeFms(1)]);
        }
        self.work(&[Act::SmallFms(7)]);
        assert_eq!(self.page().title, TITLE);
        self.stays_at(0.0, 1);
    }

    fn airspaces(&self) -> AirspacesPage {
        *self.page().nearest.unwrap().airspaces().unwrap()
    }

    /// The names that are in sight, and of the airspace at which the arrow stands.
    fn sees(&self) -> (Vec<String>, String) {
        let page = self.airspaces();
        let lines = page.lines.unwrap();
        let line = page.selected.checked_sub(page.above).unwrap();
        let told = page.told.unwrap();
        assert_eq!(lines[line].unwrap(), told, "the boxes tell of another one");
        let names = lines.iter().flatten().map(|one| one.name.as_str().into());
        (names.collect(), told.name.as_str().into())
    }

    fn sent(&self) -> Vec<u32> {
        let sent = self.airspaces().sent;
        sent.lines.iter().flatten().map(|line| line.khz).collect()
    }

    /// Whether this softkey is there to be pressed.
    fn has_key(&self, slot: usize, label: &str) -> bool {
        let key = self.page().softkeys[slot.saturating_sub(1)].unwrap();
        assert_eq!(key.label, label);
        key.look != Look::Subdued
    }
}

fn names(all: &[&str]) -> Vec<String> {
    all.iter().map(|name| (*name).to_owned()).collect()
}

/// The aircraft comes to an airspace, flies through it and away from it.
///
/// [2: ASP-005] [2: ASP-006] [2: ASP-007] [2: ASP-008] [2: ASP-009] [2: ANN-079] [2: ANN-080] [2: ANN-081]
/// [2: ANN-184] [2: ASP-030]
#[test]
fn the_flight_display_tells_how_an_airspace_lies() {
    let mut crew = among([space("ONE", [10.0, 20.0])]);
    crew.hears_of(&[AirspaceKind::ClassD]);
    for (north_nm, is) in [
        (-15.0, None),
        (-5.0, Some(Proximity::Ahead)),
        (9.0, Some(Proximity::AheadNear)),
        (15.0, Some(Proximity::Inside)),
        (21.0, Some(Proximity::Near)),
        (25.0, None),
    ] {
        crew.stays_at(north_nm, 5);
        assert_eq!(crew.is_called(), is.is_some(), "{north_nm}");
        assert_eq!(crew.is_told_of(), Vec::from_iter(is), "{north_nm}");
        assert!(!crew.is_called(), "it is read");
    }
}

/// [2: ASP-004]
#[test]
fn the_switches_are_for_the_messages_and_not_for_the_list() {
    let mut military = space("OTHER", [-3.0, 3.0]);
    military.class = AirspaceClass::Military;
    let mut crew = among([space("ONE", [-3.0, 3.0]), military]);
    crew.open_airspaces();
    crew.stays_at(0.0, 5);
    assert_eq!(crew.is_told_of(), []);
    assert_eq!(crew.airspaces().all, 2);
    crew.hears_of(&[AirspaceKind::Military]);
    crew.stays_at(0.0, 5);
    assert_eq!(crew.is_told_of(), [Proximity::Inside]);
    assert_eq!(crew.airspaces().all, 2);
}

/// A second airspace that is entered while the crew has read of the first.
///
/// [2: ASP-030]
#[test]
fn the_message_comes_anew_for_another_airspace() {
    let mut crew = among([space("ONE", [-9.0, 9.0]), space("TWO", [5.0, 9.0])]);
    crew.hears_of(&[AirspaceKind::ClassD]);
    crew.stays_at(-25.0, 5);
    crew.stays_at(-8.0, 5);
    assert_eq!(crew.is_told_of(), [Proximity::Inside, Proximity::Ahead]);
    crew.stays_at(-7.0, 5);
    assert!(!crew.is_called());
    crew.stays_at(6.0, 5);
    assert!(crew.is_called());
    assert_eq!(crew.is_told_of(), [Proximity::Inside]);
}

/// Without power nothing is known of what was around the aircraft before.
#[test]
fn a_new_flight_has_other_airspaces() {
    let mut crew = among([space("ONE", [-3.0, 3.0])]);
    crew.open_airspaces();
    assert_eq!(crew.airspaces().all, 1);
    crew.flight.deck.new_flight();
    assert_eq!(crew.flight.deck.counted.airspaces.all().count(), 0);
}

/// Three of them are in sight.
///
/// [2: ASP-013] [2: ASP-021 normal] [2: ASP-031] [2: SYS-301]
#[test]
fn the_knob_goes_through_the_airspaces_of_the_list() {
    let five = ["A", "B", "C", "D", "E"];
    let far = [2.5, 4.5, 6.5, 8.5, 10.5];
    let all = five.into_iter().zip(far);
    let mut crew = among(all.map(|(name, far)| space(name, [far, far + 1.0])));
    crew.open_airspaces();
    let first = names(&["A", "B", "C"]);
    assert_eq!(crew.sees(), (first.clone(), "A".into()));
    assert_eq!((crew.airspaces().all, crew.airspaces().above), (5, 0));
    assert_eq!(crew.airspaces().cursor, None);
    crew.work(&[Act::PushFms]);
    assert_eq!(crew.airspaces().cursor, Some(AirspaceCursor::Airspace));
    crew.work(&[Act::SmallFms(1)]);
    assert_eq!(crew.sees(), (first.clone(), "B".into()));
    crew.work(&[Act::LargeFms(1)]);
    assert_eq!(crew.sees(), (first, "C".into()));
    crew.work(&[Act::Enter]);
    assert_eq!(crew.sees(), (names(&["B", "C", "D"]), "D".into()));
    crew.work(&[Act::SmallFms(9)]);
    assert_eq!(crew.sees(), (names(&["C", "D", "E"]), "E".into()));
    crew.work(&[Act::SmallFms(-3)]);
    assert_eq!(crew.sees(), (names(&["B", "C", "D"]), "B".into()));
    // Inside the third one the one that the crew has chosen is still there, below that.
    crew.stays_at(7.0, 2);
    assert_eq!(crew.airspaces().selected, 3);
    assert_eq!(crew.sees(), (names(&["D", "E", "B"]), "B".into()));
    // Pushed again the knob belongs to the pages, and the arrow stays.
    crew.work(&[Act::PushFms]);
    assert_eq!(crew.airspaces().cursor, None);
    assert_eq!(crew.sees().1, "B");
    // The first turn opens the page group bar; the second steps to the page before.
    crew.work(&[Act::SmallFms(-1), Act::SmallFms(-1)]);
    assert_eq!(crew.page().title, "Nearest Frequencies");
}

/// [2: ASP-031]
#[test]
fn where_the_chosen_airspace_is_gone_the_first_one_is_selected() {
    let mut crew = among([space("A", [-3.0, 3.0]), space("B", [1.0, 9.0])]);
    crew.open_airspaces();
    crew.work(&[ALERTS, Act::SmallFms(1)]);
    assert_eq!(crew.sees().1, "B");
    crew.stays_at(-25.0, 2);
    assert_eq!(crew.airspaces().lines, Err(Nobody::NoneNear));
    assert_eq!(
        (crew.airspaces().cursor, crew.airspaces().told),
        (None, None)
    );
    assert!(!crew.has_key(7, "Alerts"));
    crew.stays_at(0.0, 2);
    assert_eq!((crew.sees().1, crew.airspaces().cursor), ("A".into(), None));
    // Another one is selected where only that is gone.
    crew.work(&[ALERTS]);
    crew.stays_at(6.0, 2);
    assert_eq!(crew.airspaces().cursor, Some(AirspaceCursor::Airspace));
    assert_eq!(crew.sees().1, "B");
    // When the first one returns ahead of it while the cursor stays on, it stays selected.
    crew.stays_at(0.0, 2);
    assert_eq!(crew.sees().1, "B");
}

/// [2: ASP-017] [2: ASP-018] [2: ASP-019] [2: ASP-014] [2: ASP-027] [2: CNS-085] [2: CNS-064]
#[test]
fn the_boxes_tell_of_the_airspace_that_is_selected() {
    let mut one = space("ONE", [-3.0, 3.0]);
    one.ident = Some("KONE");
    one.agency = Some("ONE TOWER");
    one.ceiling = Limit::above_sea(3_600.0);
    one.sent = (0_u32..6)
        .map(|number| ("Tower", 118_000 + number * 25))
        .collect();
    let mut crew = among([one.clone(), space("TWO", [1.0, 9.0])]);
    crew.open_airspaces();
    let told = crew.airspaces().told.unwrap();
    assert_eq!(told.ident.as_deref(), Some("KONE"));
    assert_eq!(told.agency.as_deref(), Some("ONE TOWER"));
    assert_eq!((told.class, told.floor), (AirspaceClass::D, one.floor));
    assert_eq!(told.ceiling, one.ceiling);
    let first = [118_000, 118_025, 118_050, 118_075];
    assert_eq!((crew.sent(), crew.airspaces().sent.all), (first.into(), 6));
    // The keys go to both lists. The frequency at the cursor is loaded.
    assert!(crew.has_key(7, "Alerts") && crew.has_key(8, "FREQ"));
    crew.work(&[FREQ]);
    assert_eq!(crew.airspaces().cursor, Some(AirspaceCursor::Frequency(0)));
    crew.work(&[Act::SmallFms(1), Act::LargeFms(9)]);
    assert_eq!(crew.airspaces().cursor, Some(AirspaceCursor::Frequency(5)));
    crew.work(&[]);
    assert_eq!(crew.sent(), [118_050, 118_075, 118_100, 118_125]);
    crew.work(&[Act::Enter]);
    assert_eq!(crew.page().load.unwrap().khz, 118_125);
    crew.work(&[Act::Clear, Act::ClearReleased]);
    assert_eq!(crew.page().load, None);
    let com = avionics_base::readings::Radio {
        active: is(Some(118_000.0), 100_000.0, 140_000.0),
        standby: is(Some(121_800.0), 100_000.0, 140_000.0),
        ..avionics_base::readings::Radio::default()
    };
    let flight = &mut crew.flight;
    flight.now = flight.now.after(STEP);
    let radios = [Message::measured(flight.now, UnitKind::Com, 1, com)];
    let hands = [Act::Enter, Act::Enter].map(|act| Hand {
        on: Display::MultiFunction,
        act,
    });
    let (now, deck, last) = (flight.now, &mut flight.deck, flight.events.last());
    flight.says.hand(flight.at, now, |readings| {
        let readings = Readings {
            radios: &radios,
            ..*readings
        };
        let handed = HandedOver::new(last, &readings);
        deck.step(now, handed, &hands, crew.database.as_ref())
            .unwrap();
    });
    assert!(crew.flight.deck.asks().any(|tune| {
        tune.standby
            .is_some_and(|khz| (khz.0 - 118_125.0).abs() < 1.0)
    }));
    // The other one has none, and its box and its key say so.
    crew.work(&[ALERTS, Act::SmallFms(1)]);
    crew.work(&[]);
    assert_eq!(crew.sees().1, "TWO");
    assert_eq!((crew.sent(), crew.airspaces().sent.all), (Vec::new(), 0));
    assert!(crew.has_key(7, "Alerts") && !crew.has_key(8, "FREQ"));
    crew.work(&[FREQ]);
    assert_eq!(crew.airspaces().cursor, Some(AirspaceCursor::Airspace));
    // Its list begins with the first one again.
    crew.work(&[Act::SmallFms(-1)]);
    crew.work(&[]);
    assert_eq!(crew.sent(), first);
}

/// [2: ASP-021] [2: CNS-085]
#[test]
fn the_menu_goes_to_both_lists_too() {
    let mut one = space("ONE", [-3.0, 3.0]);
    one.sent = Vec::from([("Tower", 118_000)]);
    let mut crew = among([one]);
    crew.open_airspaces();
    for (clicks, option, cursor) in [
        (0, "Select Alerts Window", AirspaceCursor::Airspace),
        (1, "Select Frequency Window", AirspaceCursor::Frequency(0)),
    ] {
        crew.work(&[Act::Menu]);
        let menu = crew.page().menu.unwrap();
        let options: Vec<_> = menu.options().collect();
        assert_eq!(options.len(), 2);
        assert_eq!(options[clicks].label, option);
        assert!(options[clicks].is_available);
        crew.work(&[Act::SmallFms(clicks as i8), Act::Enter]);
        assert_eq!(crew.airspaces().cursor, Some(cursor), "{option}");
        crew.work(&[Act::PushFms]);
    }
    crew.database = Box::new(EmptyNavDb);
    crew.stays_at(0.0, 2);
    assert_eq!(crew.airspaces().lines, Err(Nobody::NoneListed));
    crew.work(&[Act::Menu]);
    let menu = crew.page().menu.unwrap();
    assert!(menu.options().all(|option| !option.is_available));
}
