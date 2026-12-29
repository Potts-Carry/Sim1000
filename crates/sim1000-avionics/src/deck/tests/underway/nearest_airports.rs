// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window with the nearest airports on the flight display, with its softkey, its knob and its keys.

use std::{format, iter, vec};

use avionics_base::navdata::{FrequencyUse, NavDbError, WantedSurface};
use avionics_base::readings::{Kilohertz, Radio, Unit};

use super::*;
use crate::flight_display::{FlightDisplay, Window};
use crate::nearest::tests::{Around, Mood, around, field};
use crate::nearest::{MOST, Nobody};
use crate::nearest_window::{AirportWindow, Cursor, LINES, NearestWindow};
use crate::setup::{NearAirports, North, Setup};

const NEAREST: Act = Act::Softkey(11);
const ALERTS: Act = Act::Softkey(12);
const REFERENCES: Act = Act::Softkey(10);

/// A crew at the flight display, in an aircraft on the equator with the airports to the north of it.
struct Crew {
    flight: Flight,
    database: Around,
}

impl Crew {
    /// With `airports` that are three nautical miles from one another. Each has a frequency of its own.
    fn new(airports: usize) -> Self {
        let khz = (118_025..).step_by(25);
        let fields = (1..=airports).zip(khz).map(|(place, khz)| {
            let mut field = field(&format!("K{place:02}"), 3.0 * place as f64, 5_000.0);
            field.services = vec![("Tower", khz, FrequencyUse::TalkAndListen)];
            field
        });
        let mut flight = Flight::new(&[]);
        flight.says.east_deg = Some(10.0);
        flight.says.pitch_deg = Some(0.0);
        Self {
            flight,
            database: around(fields.collect(), Vec::new()),
        }
    }

    fn work(&mut self, acts: &[Act]) {
        let on = Display::Flight;
        let hands: Vec<_> = acts.iter().map(|act| Hand { on, act: *act }).collect();
        let flight = &mut self.flight;
        flight.now = flight.now.after(STEP);
        let (now, deck, last) = (flight.now, &mut flight.deck, flight.events.last());
        let khz = |khz| is(Some(khz), 100_000.0, 140_000.0);
        let radios = [1, 2].map(|number| {
            let radio = Radio {
                active: khz(121_000.0),
                standby: khz(122_000.0),
                ..Radio::default()
            };
            Message::measured(now, UnitKind::Com, number, radio)
        });
        flight.says.hand(flight.at, now, |readings| {
            let readings = Readings {
                radios: &radios,
                ..*readings
            };
            let handed = HandedOver::new(last, &readings);
            deck.step(now, handed, &hands, &self.database).unwrap();
        });
    }

    fn shown(&self) -> FlightDisplay {
        *self.flight.deck.flight_display().unwrap().unit.shown()
    }

    fn list(&self) -> NearestWindow {
        match self.shown().window {
            Some(Window::Nearest(window)) => window,
            other => panic!("{other:?}"),
        }
    }

    fn airport(&self) -> AirportWindow {
        match self.shown().window {
            Some(Window::Airport(window)) => window,
            other => panic!("{other:?}"),
        }
    }

    /// The airport at which the cursor of the list stands, and where there.
    fn at(&self) -> (String, Cursor) {
        let window = self.list();
        let lines = window.list.lines.unwrap();
        let mut from_the_first = iter::repeat_n(None, window.list.above).chain(lines);
        let near = from_the_first.nth(window.list.selected).unwrap().unwrap();
        (near.ident.as_str().to_owned(), window.cursor)
    }

    /// What the radios are asked for: which of them, and the active and the standby frequency.
    fn asks(&self) -> Vec<(Unit, [Option<u32>; 2])> {
        let khz = |khz: Option<Kilohertz>| khz.map(|khz| khz.0 as u32);
        let asks = self.flight.deck.asks();
        asks.map(|tune| (tune.radio, [khz(tune.active), khz(tune.standby)]))
            .collect()
    }
}

fn on(ident: &str, cursor: Cursor) -> (String, Cursor) {
    (ident.to_owned(), cursor)
}

/// [2: SYS-211] [2: WPT-033]
#[test]
fn the_softkey_opens_the_list_with_the_cursor_on_the_nearest() {
    let mut crew = Crew::new(30);
    crew.work(&[]);
    assert_eq!(crew.shown().window, None);
    crew.work(&[NEAREST]);
    let list = crew.list().list;
    assert_eq!(list.all, MOST);
    assert_eq!((MOST, LINES), (25, 3));
    let idents = list.lines.unwrap().map(|near| near.unwrap().ident);
    assert_eq!(
        idents.each_ref().map(|ident| ident.as_str()),
        ["K01", "K02", "K03"]
    );
    assert_eq!(crew.at(), on("K01", Cursor::Ident));
}

/// [2: SYS-448]
#[test]
fn the_ways_of_the_list_count_from_the_north_that_is_set() {
    let mut crew = Crew::new(1);
    crew.work(&[NEAREST]);
    let to = |crew: &Crew| {
        let near = crew.list().list.lines.unwrap()[0].unwrap();
        near.way.bearing.map(|to| to.0.round())
    };
    assert_eq!(to(&crew), Some(350.0));
    let mut setup = *crew.flight.deck.setup();
    setup.units.north = North::True;
    crew.flight.deck.take_setup(setup);
    crew.work(&[]);
    assert_eq!(to(&crew).map(|to| to % 360.0), Some(0.0));
}

/// [2: WPT-039] [2: WPT-110]
#[test]
fn the_softkey_and_the_clear_key_close_it() {
    for closes in [NEAREST, Act::Clear] {
        let mut crew = Crew::new(4);
        crew.work(&[NEAREST]);
        assert_eq!(crew.at(), on("K01", Cursor::Ident));
        crew.work(&[closes]);
        assert_eq!(crew.shown().window, None);
        // It begins anew, with the airport that is the nearest now.
        crew.flight.at = Some(LatLon::new(9.0 / 60.0, 0.0));
        crew.work(&[NEAREST]);
        assert_eq!(crew.at(), on("K03", Cursor::Ident));
    }
}

/// [2: WPT-110]
#[test]
fn the_knob_goes_through_the_airports_and_their_frequencies() {
    for turn in [Act::LargeFms, Act::SmallFms] {
        let mut crew = Crew::new(4);
        crew.database.fields[1].services.clear();
        crew.work(&[NEAREST]);
        let way = [
            on("K01", Cursor::Ident),
            on("K01", Cursor::Frequency),
            // This one has no frequency on which the cursor could stand.
            on("K02", Cursor::Ident),
            on("K03", Cursor::Ident),
            on("K03", Cursor::Frequency),
            on("K04", Cursor::Ident),
            on("K04", Cursor::Frequency),
        ];
        for at in &way[1..] {
            crew.work(&[turn(1)]);
            assert_eq!(crew.at(), *at);
        }
        // It ends there.
        crew.work(&[turn(1)]);
        assert_eq!(crew.at(), way[6]);
        for at in way[..6].iter().rev() {
            crew.work(&[turn(-1)]);
            assert_eq!(crew.at(), *at);
        }
        crew.work(&[turn(-1)]);
        assert_eq!(crew.at(), way[0]);
        crew.work(&[turn(4)]);
        assert_eq!(crew.at(), way[4]);
    }
}

/// [2: CNS-060] [2: CNS-065] [2: WPT-110]
#[test]
fn a_frequency_goes_into_the_standby_field_of_the_radio_in_the_box() {
    use crate::tuning::{Hand as Tunes, Kind};
    for (number, hands) in [(1, vec![]), (2, vec![Act::Radios(Tunes::Push(Kind::Com))])] {
        let mut crew = Crew::new(4);
        crew.work(&hands);
        crew.work(&[NEAREST]);
        crew.work(&[Act::LargeFms(3)]);
        assert_eq!(crew.at(), on("K02", Cursor::Frequency));
        assert_eq!(crew.asks(), []);
        crew.work(&[Act::Enter]);
        let radio = Unit {
            kind: UnitKind::Com,
            number,
        };
        assert_eq!(crew.asks(), [(radio, [None, Some(118_050)])]);
        // Once is enough, and the cursor stays.
        crew.work(&[]);
        assert_eq!(crew.asks(), []);
        assert_eq!(crew.at(), on("K02", Cursor::Frequency));
    }
}

/// [2: WPT-037]
#[test]
fn the_key_that_enters_goes_through_what_there_is_on_all_airports() {
    let mut crew = Crew::new(4);
    crew.work(&[NEAREST]);
    for ident in ["K01", "K02", "K03", "K04"] {
        assert_eq!(crew.at(), on(ident, Cursor::Ident));
        crew.work(&[Act::Enter]);
        assert_eq!(crew.airport().waypoint.ident.as_str(), ident);
        // The knob has nowhere to go there.
        crew.work(&[Act::LargeFms(1), Act::SmallFms(1)]);
        assert_eq!(crew.airport().waypoint.ident.as_str(), ident);
        crew.work(&[Act::Enter]);
    }
    // Behind the last there is none.
    assert_eq!(crew.at(), on("K04", Cursor::Ident));
}

/// [2: WPT-039]
#[test]
fn the_clear_key_goes_back_to_the_list_at_first() {
    let mut crew = Crew::new(4);
    crew.work(&[NEAREST]);
    crew.work(&[Act::Enter]);
    crew.work(&[Act::Clear]);
    assert_eq!(crew.at(), on("K02", Cursor::Ident));
    crew.work(&[Act::Enter]);
    crew.work(&[NEAREST]);
    assert_eq!(crew.shown().window, None);
}

#[test]
fn an_airport_has_what_the_database_says() {
    let mut crew = Crew::new(1);
    crew.database.fields[0].point.elevation_ft = Some(757.4);
    crew.work(&[NEAREST]);
    crew.work(&[Act::Enter]);
    let window = crew.airport();
    assert_eq!(window.waypoint.elevation_ft(), Some(757.4));
    assert_eq!(window.offset.unwrap().as_str(), "UTC-6");
    assert_eq!(window.facts.unwrap().has_fuel, Some(true));
    assert!(!window.is_unreadable);
}

/// It says so of an airport too that could be read when the list was made.
///
/// [2: WPT-108]
#[test]
fn a_database_that_cannot_be_read_is_told() {
    let mut crew = Crew::new(4);
    crew.work(&[NEAREST]);
    crew.database.mood.set(Mood::Fails(NavDbError::Unreadable));
    crew.work(&[Act::Enter]);
    let window = crew.airport();
    assert_eq!(window.waypoint.ident.as_str(), "K01");
    assert!(window.is_unreadable);
    assert_eq!(window.facts, None);
    crew.work(&[Act::Clear]);
    assert_eq!(crew.at(), on("K02", Cursor::Ident));
    crew.work(&[NEAREST]);
    crew.work(&[NEAREST]);
    assert_eq!(crew.list().list.lines, Err(Nobody::Unreadable));
    // No key does anything where there is nothing.
    crew.work(&[Act::LargeFms(1), Act::Enter]);
    assert_eq!(crew.list().list.lines, Err(Nobody::Unreadable));
}

/// [2: WPT-034] [2: WPT-108]
#[test]
fn it_says_that_there_is_no_airport_or_no_place() {
    let mut crew = Crew::new(0);
    crew.work(&[NEAREST]);
    assert_eq!(crew.list().list.lines, Err(Nobody::NoneNear));
    crew.flight.at = None;
    crew.work(&[]);
    assert_eq!(crew.list().list.lines, Err(Nobody::NoPosition));
}

/// It stands at the nearest one, whichever that is, until the crew has used it.
///
/// [2: WPT-110]
#[test]
fn an_untouched_cursor_goes_with_the_nearest_airport() {
    let mut crew = Crew::new(30);
    crew.work(&[NEAREST]);
    assert_eq!(crew.at(), on("K01", Cursor::Ident));
    crew.flight.at = Some(LatLon::new(40.0 / 60.0, 0.0));
    crew.work(&[]);
    assert_eq!(crew.at(), on("K13", Cursor::Ident));
    let list = crew.list().list;
    assert_eq!((list.above, list.selected), (0, 0));
}

/// [2: WPT-110]
#[test]
fn a_hand_that_follows_the_softkey_at_once_finds_the_airports() {
    let mut crew = Crew::new(4);
    crew.work(&[NEAREST, Act::LargeFms(2)]);
    assert_eq!(crew.at(), on("K02", Cursor::Ident));
}

/// Another one that comes nearer goes above it.
#[test]
fn the_cursor_stays_at_its_airport() {
    let mut crew = Crew::new(4);
    crew.work(&[NEAREST]);
    crew.work(&[Act::LargeFms(1)]);
    crew.flight.at = Some(LatLon::new(10.0 / 60.0, 0.0));
    crew.work(&[]);
    assert_eq!(crew.at(), on("K01", Cursor::Frequency));
    let list = crew.list().list;
    assert_eq!((list.above, list.selected), (1, 3));
}

#[test]
fn there_is_one_window_in_the_corner() {
    let others = [ALERTS, REFERENCES, Act::FlightPlan, Act::DirectTo];
    for other in others {
        let mut crew = Crew::new(4);
        crew.work(&[NEAREST]);
        crew.work(&[other]);
        let window = crew.shown().window.unwrap();
        assert!(!matches!(window, Window::Nearest(_)), "{other:?}");
        // Without the other one there would be none.
        crew.work(&[other]);
        assert_eq!(crew.shown().window, None, "{other:?}");
        crew.work(&[other]);
        crew.work(&[NEAREST]);
        assert_eq!(crew.at(), on("K01", Cursor::Ident));
        crew.work(&[NEAREST]);
        assert_eq!(crew.shown().window, None, "{other:?}");
    }
}

/// 02177-03b#s5-5-direct-to-navigation: the airport that is selected here is the one to fly to.
#[test]
fn the_crew_flies_direct_to_the_airport_that_is_selected() {
    let direct = |crew: &Crew| match crew.shown().window {
        Some(Window::Direct(window)) => window.found.unwrap().waypoint.ident,
        other => panic!("{other:?}"),
    };
    let mut crew = Crew::new(4);
    crew.work(&[NEAREST]);
    crew.work(&[Act::LargeFms(2)]);
    crew.work(&[Act::DirectTo]);
    assert_eq!(direct(&crew).as_str(), "K02");
    // The same while its facts are open.
    crew.work(&[NEAREST]);
    crew.work(&[Act::LargeFms(4)]);
    crew.work(&[Act::Enter]);
    crew.work(&[Act::DirectTo]);
    assert_eq!(direct(&crew).as_str(), "K03");
    crew.work(&[Act::Enter, Act::Enter]);
    assert_eq!(crew.flight.goal(), "K03");
}

#[test]
fn an_unusual_attitude_closes_it() {
    let mut crew = Crew::new(4);
    crew.work(&[NEAREST]);
    crew.flight.says.pitch_deg = Some(45.0);
    crew.work(&[]);
    assert_eq!(crew.shown().window, None);
    // Its key does nothing for as long.
    crew.work(&[NEAREST]);
    assert_eq!(crew.shown().window, None);
    crew.flight.says.pitch_deg = Some(0.0);
    crew.work(&[]);
    assert_eq!(crew.shown().window, None);
    crew.work(&[NEAREST]);
    assert_eq!(crew.at(), on("K01", Cursor::Ident));
}

/// [2: WPT-049]
#[test]
fn the_list_has_the_airports_with_the_runway_that_the_crew_wants() {
    let mut crew = Crew::new(3);
    let fields = [
        field("K01", 3.0, 2_900.0),
        field("K02", 6.0, 3_000.0),
        field("K03", 9.0, 6_000.0),
    ];
    crew.database = around(fields.to_vec(), Vec::new());
    crew.work(&[NEAREST]);
    let listed = |crew: &Crew| {
        let lines = crew.list().list.lines.unwrap().into_iter().flatten();
        lines.map(|near| near.ident).collect::<Vec<_>>()
    };
    let named = |names: &[&str]| -> Vec<_> {
        let names = names.iter().map(|name| Ident::new(name).unwrap());
        names.collect()
    };
    assert_eq!(listed(&crew), named(&["K02", "K03"]));
    for (surface, runway_ft, names) in [
        (WantedSurface::HardOnly, 3_001, &["K03"][..]),
        (WantedSurface::Any, 0, &["K01", "K02", "K03"]),
        (WantedSurface::HardOrSoft, 2_900, &["K01", "K02", "K03"]),
    ] {
        crew.flight.deck.take_setup(Setup {
            near_airports: NearAirports { surface, runway_ft },
            ..Setup::default()
        });
        crew.work(&[]);
        assert_eq!(listed(&crew), named(names), "{surface:?} {runway_ft}");
    }
    let near_airports = NearAirports {
        surface: WantedSurface::WaterOnly,
        runway_ft: 0,
    };
    crew.flight.deck.take_setup(Setup {
        near_airports,
        ..Setup::default()
    });
    crew.work(&[]);
    assert_eq!(crew.list().list.lines, Err(Nobody::NoneNear));
}

/// What the crew has under its hand does not go while it is there.
///
/// [2: WPT-117 normal]
#[test]
fn the_airport_at_the_cursor_stays_when_it_is_not_wanted_any_more() {
    for (hand, stays) in [(&[][..], &[][..]), (&[Act::LargeFms(2)], &["K02"])] {
        let mut crew = Crew::new(3);
        crew.work(&[NEAREST]);
        crew.work(hand);
        crew.flight.deck.take_setup(Setup {
            near_airports: NearAirports {
                runway_ft: 5_001,
                ..NearAirports::default()
            },
            ..Setup::default()
        });
        let listed = |crew: &Crew| {
            let lines = crew.list().list.lines.ok().into_iter().flatten().flatten();
            let idents = lines.map(|near| near.ident.as_str().to_owned());
            idents.collect::<Vec<_>>()
        };
        crew.work(&[]);
        assert_eq!(listed(&crew), stays);
        crew.work(&[NEAREST]);
        crew.work(&[NEAREST]);
        assert!(listed(&crew).is_empty());
    }
}
