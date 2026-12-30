// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

mod prediction;
mod services;

use core::time::Duration;
use std::boxed::Box;
use std::vec;
use std::vec::Vec;

use avionics_base::navdata::NavDb;
use avionics_base::readings::{
    Display as Report, Quantity, Range, Reading, Readings, SecondsOfDay, Variation,
};
use avionics_base::step::{Events, HandedOver};
use avionics_base::time::Time;

use super::*;
use crate::deck::{Almanac, Deck, Hand, Lent};
use crate::multi_function_display::MultiFunctionDisplay;
use crate::setup::North;
use crate::softkeys::Display;
use crate::unit::Act;

struct Empty;

impl NavDb for Empty {}

fn is<Q: Quantity>(value: f64) -> Reading<Q> {
    Reading::measured(value, Range::new(value - 1.0, value + 1.0).unwrap())
}

const GPS: UnitKind = UnitKind::SatelliteReceiver;
/// The keys of the page.
const FIRST: Act = Act::Softkey(4);
const SECOND: Act = Act::Softkey(5);

/// One satellite as a receiver tells of it: its number, its direction, its height, how strong it is, and how far the
/// receiver has got with it.
fn satellite(
    number: u8,
    [azimuth, elevation, signal]: [f64; 3],
    reception: Reception,
) -> Satellite {
    Satellite {
        azimuth: is(azimuth),
        elevation: is(elevation),
        signal: is(signal),
        reception: Reading::told(reception),
        is_corrected: Reading::told(reception == Reception::Used),
        ..Satellite::of(number)
    }
}

/// What a receiver says.
#[derive(Clone)]
struct Told {
    position: Position,
    track: Track,
    utc_s: Option<f64>,
    /// When the day began, where the receiver tells the date.
    day_s: Option<f64>,
    satellites: Vec<Satellite>,
}

impl Told {
    fn nothing() -> Self {
        Self {
            position: Position::default(),
            track: Track::default(),
            utc_s: None,
            day_s: None,
            satellites: Vec::new(),
        }
    }

    /// A place over North America with its height, and corrections.
    fn flies() -> Self {
        Self {
            position: Position {
                latitude: is(38.0),
                longitude: is(-97.0),
                height_above_sea: is(4_500.0),
                accuracy: is(30.0),
                height_accuracy: is(45.0),
                is_corrected: Reading::told(true),
                ..Position::default()
            },
            track: Track {
                true_track: is(95.0),
                ground_speed: is(121.4),
            },
            utc_s: Some(11_432.0),
            day_s: None,
            satellites: vec![
                satellite(9, [0.0, 0.0, 41.0], Reception::Used),
                satellite(4, [120.0, 0.0, 38.0], Reception::Used),
                satellite(27, [240.0, 0.0, 39.5], Reception::Used),
                satellite(12, [10.0, 90.0, 47.0], Reception::Used),
            ],
        }
    }
}

/// An aircraft in which the crew has opened the page, with what its two receivers say in each step.
struct Aircraft {
    deck: Box<Deck>,
    events: Events,
    now: Time,
    receivers: [Told; 2],
    east: Option<f64>,
    almanac: Option<Almanac>,
    database: Box<dyn NavDb>,
    /// What both displays get, volts.
    supply: f64,
}

impl Aircraft {
    fn new() -> Self {
        let mut aircraft = Self {
            deck: Box::default(),
            events: Events::new(),
            now: Time::START,
            receivers: [Told::flies(), Told::nothing()],
            east: Some(5.0),
            almanac: None,
            database: Box::new(Empty),
            supply: 28.0,
        };
        // The group `Aux` is the third after the map, and the page its third.
        aircraft.step(&[Act::LargeFms(3), Act::SmallFms(2)]);
        assert_eq!(aircraft.shown().title, "GPS Status");
        aircraft
    }

    fn step(&mut self, acts: &[Act]) {
        self.now = self.now.after(Duration::from_millis(100));
        let now = self.now;
        let supply = |number| {
            let report = Report {
                supply: is(self.supply),
                ..Report::default()
            };
            Message::measured(now, UnitKind::Display, number, report)
        };
        let both = || (1..=2).zip(&self.receivers);
        let positions: Vec<_> = both()
            .map(|(number, told)| Message::measured(now, GPS, number, told.position))
            .collect();
        let tracks: Vec<_> = both()
            .map(|(number, told)| Message::measured(now, GPS, number, told.track))
            .collect();
        let utc: Vec<_> = both()
            .filter_map(|(number, told)| {
                let of_day = told.utc_s?;
                let time: Reading<SecondsOfDay> = is(of_day);
                let without_date = Utc {
                    time,
                    ..Utc::default()
                };
                let utc = told.day_s.map(|day_s| Utc::of(day_s + of_day));
                let utc = utc.unwrap_or(without_date);
                Some(Message::measured(now, GPS, number, utc))
            })
            .collect();
        let satellites: Vec<_> = both()
            .flat_map(|(number, told)| {
                let all = told.satellites.iter();
                all.map(move |one| Message::measured(now, GPS, number, *one))
            })
            .collect();
        let variation = self.east.map(|east| {
            let variation = Variation { east: is(east) };
            Message::measured(now, GPS, 1, variation)
        });
        let readings = Readings {
            displays: &[supply(1), supply(2)],
            position: &positions,
            track: &tracks,
            utc: &utc,
            satellites: &satellites,
            variation,
            ..Readings::NONE
        };
        let on = Display::MultiFunction;
        let hands: Vec<_> = acts.iter().map(|act| Hand { on, act: *act }).collect();
        let handed = HandedOver::new(self.events.last(), &readings);
        let lent = Lent {
            almanac: self.almanac,
            ..Lent::default()
        };
        self.deck
            .step_with(now, handed, &hands, &*self.database, lent)
            .unwrap();
    }

    fn shown(&self) -> &MultiFunctionDisplay {
        self.deck.multi_function_display().unwrap().unit.shown()
    }

    fn page(&self) -> GpsPage {
        self.shown().receivers.unwrap()
    }

    /// The page after one more step.
    fn next(&mut self) -> GpsPage {
        self.step(&[]);
        self.page()
    }

    /// The labels of the keys in these slots whose bars show on.
    fn lit(&self) -> Vec<&'static str> {
        let keys = [3, 4, 6, 7].map(|place: usize| self.shown().softkeys[place].unwrap());
        let lit = keys.into_iter().filter(|key| key.bar == Some(true));
        lit.map(|key| key.label).collect()
    }
}

fn numbers(page: &GpsPage) -> Vec<u8> {
    page.satellites
        .iter()
        .flatten()
        .map(|one| one.number)
        .collect()
}

/// [2: SYS-118] [2: SYS-120] [2: SYS-282]
#[test]
fn a_softkey_chooses_the_receiver_that_is_looked_at() {
    let mut aircraft = Aircraft::new();
    aircraft.receivers[1] = Told {
        satellites: vec![satellite(3, [40.0, 50.0, 40.0], Reception::Ready)],
        ..Told::nothing()
    };
    let first = aircraft.next();
    assert_eq!((first.receiver, first.active), (1, 1));
    assert_eq!(numbers(&first), [4, 9, 12, 27]);
    assert!(first.found.at.is_some());
    assert_eq!(aircraft.lit(), ["GPS1", "SBAS"]);
    aircraft.step(&[SECOND]);
    let second = aircraft.page();
    assert_eq!((second.receiver, second.active), (2, 1));
    assert_eq!(numbers(&second), [3]);
    assert_eq!(second.found, Found::default());
    // The box of the state is that of the receiver by which the deck goes.
    assert_eq!(second.solution.name(), "3D DIFF NAV");
    assert_eq!(aircraft.lit(), ["GPS2", "SBAS"]);
    aircraft.step(&[SECOND]);
    assert_eq!(aircraft.page().receiver, 2);
    aircraft.step(&[FIRST]);
    assert_eq!(aircraft.page().receiver, 1);
}

/// [2: SYS-120]
#[test]
fn the_menu_offers_the_receiver_that_is_not_looked_at() {
    let mut aircraft = Aircraft::new();
    for (number, other) in [(1, "GPS2"), (2, "GPS1"), (1, "GPS2")] {
        assert_eq!(aircraft.page().receiver, number);
        aircraft.step(&[Act::Menu]);
        let menu = aircraft.shown().menu.unwrap();
        let can: Vec<_> = menu
            .options()
            .filter(|option| option.is_available)
            .map(|option| option.label)
            .collect();
        assert_eq!(can, [other]);
        assert_eq!(menu.chosen(), Some(other));
        aircraft.step(&[Act::Enter]);
        assert_eq!(aircraft.shown().menu, None);
    }
}

/// [2: SYS-125] [2: SYS-126] [2: SYS-126 failure]
#[test]
fn the_solution_goes_by_the_place_the_height_and_the_corrections() {
    let mut aircraft = Aircraft::new();
    let whole = aircraft.receivers[0].position;
    let without_height = Position {
        height_above_sea: Reading::no_data(),
        ..whole
    };
    let without_corrections = |position: Position| Position {
        is_corrected: Reading::told(false),
        ..position
    };
    for (position, wanted) in [
        (whole, "3D DIFF NAV"),
        (without_corrections(whole), "3D NAV"),
        (without_height, "2D DIFF NAV"),
        (without_corrections(without_height), "2D NAV"),
        (Position::default(), "ACQUIRING"),
    ] {
        aircraft.receivers[0].position = position;
        assert_eq!(aircraft.next().solution.name(), wanted);
    }
}

/// [2: SYS-123] [2: SYS-124] [2: SYS-472]
#[test]
fn the_box_tells_what_the_receiver_makes_of_its_satellites() {
    let mut aircraft = Aircraft::new();
    let found = aircraft.next().found;
    assert_eq!(found.accuracy_ft, Some(30.0));
    assert_eq!(found.height_accuracy_ft, Some(45.0));
    // Of three around the horizon and one overhead: the root of 4/3.
    let dilution = found.dilution.unwrap();
    assert!((dilution - 1.154_7).abs() < 1e-3, "{dilution}");
    let at = found.at.unwrap();
    assert_eq!([at.lat_deg, at.lon_deg], [38.0, -97.0]);
    assert_eq!(found.time, Some(Duration::from_secs(11_432)));
    assert_eq!(found.height_ft, Some(4_500.0));
    assert_eq!(found.ground_kt, Some(121.4));
    // 95 degrees from true north, which lies 5 to the west of the magnetic one.
    assert_eq!(found.track, Some(90));
    aircraft.east = None;
    assert_eq!(aircraft.next().found.track, None);
    assert_eq!(aircraft.page().units.north, North::Magnetic);
}

/// [2: SYS-124 limit]
#[test]
fn only_satellites_that_are_used_and_tell_how_far_they_are_make_the_dilution() {
    let mut aircraft = Aircraft::new();
    let used = aircraft.receivers[0].satellites.clone();
    let of = |aircraft: &mut Aircraft, satellites: Vec<Satellite>| {
        aircraft.receivers[0].satellites = satellites;
        aircraft.next().found.dilution
    };
    let all = of(&mut aircraft, used.clone());
    assert!(all.is_some());
    for other in [
        satellite(20, [60.0, 10.0, 40.0], Reception::Ready),
        satellite(20, [60.0, 10.0, 40.0], Reception::Excluded),
        satellite(131, [200.0, 30.0, 40.0], Reception::Used),
        Satellite {
            azimuth: Reading::no_data(),
            ..satellite(20, [60.0, 10.0, 40.0], Reception::Used)
        },
    ] {
        let with = [used.clone(), vec![other]].concat();
        assert_eq!(of(&mut aircraft, with), all, "{other:?}");
    }
    let without_one = used[..3].to_vec();
    let [first, second, ..] = used[..] else {
        panic!("{used:?}");
    };
    assert_eq!(of(&mut aircraft, vec![first, second]), None);
    // Those at the horizon say nothing of the height, but tell the place.
    assert!(of(&mut aircraft, without_one).is_some());
}

/// [2: SYS-140] [2: SYS-474]
#[test]
fn the_satellites_stand_by_their_numbers_and_those_without_room_are_counted() {
    let mut aircraft = Aircraft::new();
    let many = |numbers: core::ops::RangeInclusive<u8>| {
        let all = numbers.rev();
        all.map(|number| satellite(number, [f64::from(number), 30.0, 40.0], Reception::Ready))
            .collect()
    };
    aircraft.receivers[0].satellites = many(1..=24);
    let page = aircraft.next();
    assert_eq!(numbers(&page), (1..=24).collect::<Vec<_>>());
    assert_eq!(page.left_out, 0);
    aircraft.receivers[0].satellites = many(1..=27);
    let page = aircraft.next();
    assert_eq!(numbers(&page), (1..=24).collect::<Vec<_>>());
    assert_eq!(page.left_out, 3);
}

/// [2: SYS-140 invalid]
#[test]
fn what_is_not_told_of_a_satellite_stays_away() {
    let mut aircraft = Aircraft::new();
    aircraft.receivers[0].satellites = vec![
        Satellite::of(5),
        Satellite {
            reception: Reading::told(Reception::Sought),
            ..Satellite::of(6)
        },
    ];
    let page = aircraft.next();
    let wanted = InView {
        number: 6,
        toward: None,
        signal: None,
        reception: Reception::Sought,
        is_corrected: false,
    };
    let seen: Vec<_> = page.satellites.into_iter().flatten().collect();
    assert_eq!(seen, [wanted]);
    // A receiver that is silent has none any more.
    aircraft.receivers = [Told::nothing(), Told::nothing()];
    let page = aircraft.next();
    assert_eq!(numbers(&page), []);
    assert_eq!(page.found, Found::default());
}
