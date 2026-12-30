// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::calendar::Date;
use avionics_base::memory::{Ident, List};
use avionics_base::outlook::{Asked, Foreseen, Off, Outlook};
use avionics_base::readings::Feet;

use super::*;
use crate::setup::{Setup, TimeSetting};
use crate::softkeys::levels::Look;
use crate::trip_page::End;
use crate::waypoint::tests::few;

mod follow;

const PREDICTION: Act = Act::Softkey(7);
const SERVICES: Act = Act::Softkey(8);
/// The day of the test, and the time to the minute in it at which the box is opened.
const DAY: Date = Date {
    year: 2021,
    month: 2,
    day: 17,
};
const DAY_S: f64 = 1_613_520_000.0;
const OPENED: Duration = Duration::from_secs(3 * 3_600 + 10 * 60);
const OPENED_S: f64 = DAY_S + 11_400.0;
/// So many steps one prediction takes.
const STEPS: usize = 7;

/// The place that a receiver will have, and for how many feet it vouches.
fn answer(asked: Asked, vouches_ft: Option<f64>) -> Outlook {
    let off = |feet| Off {
        across: Feet(feet),
        height: None,
    };
    Outlook {
        asked,
        satellites: List::new(),
        place: Some(Foreseen {
            accuracy: off(20.0),
            protection: vouches_ft.map(off),
            is_corrected: false,
        }),
    }
}

fn good(asked: Asked) -> Option<Outlook> {
    Some(answer(asked, Some(200.0)))
}

fn is_near(asked: Asked, unix_s: f64) -> bool {
    (asked.unix_s - unix_s).abs() < 1.0
}

/// Good but for this many minutes after the time at which the box was opened.
fn bad_at<const MINUTES: i32>(asked: Asked) -> Option<Outlook> {
    let is_then = is_near(asked, OPENED_S + f64::from(MINUTES) * 60.0);
    Some(answer(asked, (!is_then).then_some(200.0)))
}

/// Without an answer for that time.
fn silent_at<const MINUTES: i32>(asked: Asked) -> Option<Outlook> {
    good(asked).filter(|_| !is_near(asked, OPENED_S + f64::from(MINUTES) * 60.0))
}

/// Good for this many degrees north only.
fn good_in<const NORTH: i32>(asked: Asked) -> Option<Outlook> {
    let is_there = (asked.at.lat_deg - f64::from(NORTH)).abs() < 1e-6;
    Some(answer(asked, is_there.then_some(200.0)))
}

/// Good around this many minutes after the beginning of the day of the test only.
fn good_around<const MINUTES: i32>(asked: Asked) -> Option<Outlook> {
    let off = asked.unix_s - DAY_S - f64::from(MINUTES) * 60.0;
    Some(answer(asked, (off.abs() < 901.0).then_some(200.0)))
}

/// Over North America with a date, the box open and no cursor in it.
fn with(almanac: Almanac) -> Aircraft {
    let mut aircraft = Aircraft::new();
    aircraft.almanac = Some(almanac);
    aircraft.database = Box::new(few());
    aircraft.receivers[0].day_s = Some(DAY_S);
    aircraft.step(&[]);
    aircraft.step(&[PREDICTION]);
    aircraft
}

impl Aircraft {
    fn prediction(&self) -> Prediction {
        self.page().prediction.unwrap()
    }

    fn field(&self) -> Option<Field> {
        self.prediction().cursor.map(|(field, _)| field)
    }

    /// Puts the cursor on this field, whichever had it.
    fn go_to(&mut self, field: Field) {
        if self.field().is_none() {
            self.step(&[Act::PushFms]);
        }
        let place = match field {
            Field::Waypoint => 0,
            Field::Time => 1,
            Field::Date => 2,
            Field::Compute => 3,
        };
        self.step(&[Act::LargeFms(-3), Act::LargeFms(place)]);
        assert_eq!(self.field(), Some(field));
    }

    /// What comes of it when the crew asks.
    fn computed(&mut self) -> Verdict {
        self.go_to(Field::Compute);
        self.step(&[Act::Enter]);
        for _ in 0..STEPS {
            self.step(&[]);
        }
        self.prediction().verdict
    }
}

/// The key shows the box in the place of the services, and the button says how far it is.
///
/// [2: SYS-131] [2: SYS-133] [2: SYS-134] [2: SYS-135] [2: SYS-477]
#[test]
fn the_crew_asks_whether_the_receiver_will_vouch() {
    let mut aircraft = with(good);
    assert_eq!(aircraft.lit(), ["GPS1", "RAIM"]);
    let box_ = aircraft.prediction();
    assert_eq!(box_.waypoint, End::Here);
    assert_eq!((box_.time, box_.date), (Some(OPENED), Some(DAY)));
    assert_eq!((box_.verdict, box_.cursor), (Verdict::Unknown, None));
    aircraft.go_to(Field::Compute);
    assert_eq!(aircraft.prediction().verdict.name(), "Compute RAIM?");
    aircraft.step(&[Act::Enter]);
    for _ in 1..STEPS {
        let says = aircraft.prediction().verdict.name();
        assert_eq!(says, "Computing Availability");
        // Pressed again meanwhile it changes nothing.
        aircraft.step(&[Act::Enter]);
    }
    assert_eq!(aircraft.prediction().verdict.name(), "RAIM Available");
}

/// A gap at any of the times makes it unavailable, and one outside of the half hour does not.
///
/// [2: SYS-129] [2: SYS-129 limit] [2: SYS-136] [2: SYS-476]
#[test]
fn it_is_asked_for_a_quarter_of_an_hour_before_and_after_the_arrival() {
    let within: [Almanac; STEPS] = [
        bad_at::<-15>,
        bad_at::<-10>,
        bad_at::<-5>,
        bad_at::<0>,
        bad_at::<5>,
        bad_at::<10>,
        bad_at::<15>,
    ];
    for almanac in within {
        let verdict = with(almanac).computed();
        assert_eq!(verdict.name(), "RAIM not Available");
    }
    let beyond: [Almanac; 2] = [bad_at::<-20>, bad_at::<20>];
    for almanac in beyond {
        assert_eq!(with(almanac).computed(), Verdict::Available);
    }
}

/// Three tenths of a nautical mile are 1,822.8 feet.
///
/// [2: SYS-476 limit]
#[test]
fn the_receiver_has_to_vouch_for_the_limit_of_an_approach() {
    let good: Almanac = |asked| Some(answer(asked, Some(1_822.8)));
    assert_eq!(with(good).computed(), Verdict::Available);
    let bad: [Almanac; 4] = [
        |asked| Some(answer(asked, Some(1_822.9))),
        |asked| Some(answer(asked, Some(f64::NAN))),
        // It has a place, and vouches for none.
        |asked| Some(answer(asked, None)),
        // It has none.
        |asked| {
            let nowhere = Outlook {
                place: None,
                ..answer(asked, None)
            };
            Some(nowhere)
        },
    ];
    for almanac in bad {
        assert_eq!(with(almanac).computed(), Verdict::Unavailable);
    }
}

/// [2: SYS-476 failure]
#[test]
fn without_an_answer_there_is_no_result() {
    let of_another: Almanac = |asked| {
        let another = Asked {
            unix_s: asked.unix_s + 1.0,
            ..asked
        };
        good(another)
    };
    let silent: [Almanac; 3] = [silent_at::<-15>, silent_at::<15>, of_another];
    for almanac in silent {
        assert_eq!(with(almanac).computed(), Verdict::Unknown);
    }
}

/// Three beacons have the name, of which the nearest lies 9 degrees north, as the aircraft does 38.
///
/// [2: SYS-131] [2: SYS-133]
#[test]
fn it_is_asked_for_the_waypoint_of_the_crew() {
    let mut aircraft = with(good_in::<5>);
    assert_eq!(aircraft.computed(), Verdict::Unavailable);
    aircraft.go_to(Field::Waypoint);
    // I, and the database adds the other letter.
    aircraft.step(&[Act::SmallFms(9)]);
    let Some((Field::Waypoint, Entry::Name(name))) = aircraft.prediction().cursor else {
        panic!("no name is entered");
    };
    assert_eq!(&*name.ident(), "IA");
    // Until it is confirmed the result is that of the place before.
    assert_eq!(aircraft.prediction().verdict, Verdict::Unavailable);
    aircraft.step(&[Act::Enter]);
    let all = aircraft.prediction().duplicates.unwrap();
    assert_eq!((&*all.ident, all.all, all.selected), ("IA", 3, 0));
    aircraft.step(&[Act::SmallFms(1)]);
    assert_eq!(aircraft.prediction().duplicates.unwrap().selected, 1);
    assert_eq!(aircraft.prediction().waypoint, End::Here);
    aircraft.step(&[Act::Enter]);
    let box_ = aircraft.prediction();
    let beacon = End::Waypoint(Ident::new("IA").unwrap());
    assert_eq!((box_.waypoint, box_.duplicates), (beacon, None));
    assert_eq!(box_.verdict, Verdict::Unknown);
    assert_eq!(aircraft.field(), Some(Field::Time));
    assert_eq!(aircraft.computed(), Verdict::Available);
}

/// [2: SYS-131] [2: SYS-131 invalid] [2: SYS-133] [2: SYS-477]
#[test]
fn it_is_asked_for_the_time_and_the_date_of_the_crew() {
    // The day behind, at 15:31.
    let mut aircraft = with(good_around::<{ 1_440 + 15 * 60 + 31 }>);
    assert_eq!(aircraft.computed(), Verdict::Unavailable);
    aircraft.go_to(Field::Time);
    aircraft.step(&[Act::SmallFms(12), Act::LargeFms(1), Act::SmallFms(21)]);
    let clock = Some((Field::Time, Entry::Clock([15, 31], 1)));
    assert_eq!(aircraft.prediction().cursor, clock);
    // It is not confirmed yet.
    assert_eq!(aircraft.prediction().time, Some(OPENED));
    assert_eq!(aircraft.prediction().verdict, Verdict::Unavailable);
    aircraft.step(&[Act::Enter]);
    let arrival = Duration::from_secs(15 * 3_600 + 31 * 60);
    assert_eq!(aircraft.prediction().time, Some(arrival));
    assert_eq!(aircraft.prediction().verdict, Verdict::Unknown);
    assert_eq!(aircraft.computed(), Verdict::Unavailable);
    // The last of February is there, and the day behind it is not.
    aircraft.go_to(Field::Date);
    aircraft.step(&[Act::SmallFms(12), Act::Enter]);
    let no_day = Date { day: 29, ..DAY };
    let entered = Some((Field::Date, Entry::Day(no_day, 0)));
    assert_eq!(aircraft.prediction().cursor, entered);
    assert_eq!(aircraft.prediction().date, Some(DAY));
    aircraft.step(&[Act::SmallFms(-11), Act::Enter]);
    assert_eq!(aircraft.field(), Some(Field::Compute));
    assert_eq!(aircraft.prediction().date, Some(Date { day: 18, ..DAY }));
    assert_eq!(aircraft.computed(), Verdict::Available);
}

/// [2: SYS-137] [2: SYS-477]
#[test]
fn the_menu_takes_the_present_position() {
    const HERE: &str = "Set WPT to Present Position";
    let mut aircraft = with(good_in::<38>);
    let offers = |aircraft: &Aircraft| {
        let menu = aircraft.shown().menu.unwrap();
        let mut options = menu.options();
        let is_available = options.find(|one| one.label == HERE).unwrap().is_available;
        (is_available, menu.chosen())
    };
    aircraft.step(&[Act::Menu]);
    // Without the cursor on the waypoint there is nothing to set.
    assert_eq!(offers(&aircraft), (false, Some("GPS2")));
    aircraft.step(&[Act::Clear, Act::ClearReleased]);
    aircraft.go_to(Field::Waypoint);
    aircraft.step(&[Act::SmallFms(9), Act::Enter, Act::Enter]);
    assert_eq!(aircraft.computed(), Verdict::Unavailable);
    aircraft.go_to(Field::Waypoint);
    aircraft.step(&[Act::Menu]);
    assert_eq!(offers(&aircraft), (true, Some(HERE)));
    aircraft.step(&[Act::Enter]);
    assert!(aircraft.shown().menu.is_none());
    assert_eq!(aircraft.prediction().waypoint, End::Here);
    assert_eq!(aircraft.field(), Some(Field::Waypoint));
    assert_eq!(aircraft.prediction().verdict, Verdict::Unknown);
    aircraft.step(&[Act::Enter]);
    assert_eq!(aircraft.field(), Some(Field::Time));
    assert_eq!(aircraft.computed(), Verdict::Available);
}

/// The same waypoint, time and date once more leave the result as it is.
///
/// [2: SYS-477]
#[test]
fn a_result_stays_with_what_it_is_for() {
    let mut aircraft = with(good);
    // I, of which the nearest is taken.
    let beacon = [Act::SmallFms(9), Act::Enter, Act::Enter];
    aircraft.go_to(Field::Waypoint);
    aircraft.step(&beacon);
    assert_eq!(aircraft.computed(), Verdict::Available);
    aircraft.go_to(Field::Waypoint);
    aircraft.step(&beacon);
    assert_eq!(aircraft.field(), Some(Field::Time));
    aircraft.step(&[Act::Enter, Act::Enter]);
    assert_eq!(aircraft.field(), Some(Field::Compute));
    aircraft.go_to(Field::Time);
    aircraft.step(&[Act::SmallFms(1), Act::SmallFms(-1), Act::Enter]);
    aircraft.step(&[Act::SmallFms(1), Act::SmallFms(-1), Act::Enter]);
    assert_eq!(aircraft.prediction().verdict, Verdict::Available);
    // It stays while the crew looks at something else, and the cursor goes.
    aircraft.step(&[SERVICES]);
    assert_eq!(aircraft.lit(), ["GPS1", "SBAS"]);
    assert_eq!(aircraft.page().prediction, None);
    aircraft.step(&[PREDICTION]);
    assert_eq!(aircraft.prediction().verdict, Verdict::Available);
    assert_eq!(aircraft.field(), None);
    aircraft.step(&[Act::PushFms, Act::PushFms]);
    // The first click opens the window of the pages.
    aircraft.step(&[Act::SmallFms(-2)]);
    assert_ne!(aircraft.shown().title, "GPS Status");
    aircraft.step(&[Act::SmallFms(1)]);
    assert_eq!(aircraft.prediction().verdict, Verdict::Available);
}

/// [2: SYS-477 invalid]
#[test]
fn the_button_leads_to_what_lacks() {
    let mut aircraft = with(good);
    aircraft.receivers[0] = Told::nothing();
    *aircraft.deck = Deck::default();
    aircraft.step(&[Act::LargeFms(3), Act::SmallFms(2)]);
    aircraft.step(&[PREDICTION]);
    let ask = |aircraft: &mut Aircraft| {
        aircraft.go_to(Field::Compute);
        aircraft.step(&[Act::Enter]);
        (aircraft.field().unwrap(), aircraft.prediction().verdict)
    };
    assert_eq!(ask(&mut aircraft), (Field::Waypoint, Verdict::Unknown));
    aircraft.receivers[0].position = Told::flies().position;
    assert_eq!(ask(&mut aircraft), (Field::Time, Verdict::Unknown));
    // The receiver tells the time and no date, which the crew has to give.
    aircraft.receivers[0].utc_s = Some(11_432.0);
    assert_eq!(ask(&mut aircraft), (Field::Date, Verdict::Unknown));
    assert_eq!(aircraft.prediction().time, Some(OPENED));
    assert_eq!(aircraft.prediction().date, None);
    aircraft.step(&[Act::SmallFms(1), Act::Enter]);
    assert_eq!(aircraft.computed(), Verdict::Available);
}

/// [2: SYS-477 failure]
#[test]
fn without_an_almanac_the_box_stays_away() {
    let mut aircraft = Aircraft::new();
    let key = aircraft.shown().softkeys[6].unwrap();
    assert_eq!(key.label, "RAIM");
    assert_eq!((key.look, key.bar), (Look::Subdued, Some(false)));
    aircraft.step(&[PREDICTION]);
    assert_eq!(aircraft.page().prediction, None);
    assert_eq!(aircraft.lit(), ["GPS1", "SBAS"]);
    aircraft.step(&[Act::PushFms]);
    assert_eq!(aircraft.page().cursor, Some(Service::Egnos));
    // One that a host has no more takes the box away with it.
    let mut aircraft = with(good);
    assert!(aircraft.page().prediction.is_some());
    aircraft.almanac = None;
    aircraft.step(&[]);
    assert_eq!(aircraft.page().prediction, None);
    assert_eq!(aircraft.lit(), ["GPS1", "SBAS"]);
}

/// In another form of the time the arrival is the same moment, here on the day before.
///
/// [2: SYS-477]
#[test]
fn the_arrival_is_told_in_the_time_of_the_crew() {
    let mut aircraft = with(good_around::<190>);
    assert_eq!(aircraft.computed(), Verdict::Available);
    let time = TimeSetting {
        format: TimeFormat::LocalTwentyFour,
        offset_min: -300,
    };
    let setup = Setup {
        time,
        ..*aircraft.deck.setup()
    };
    aircraft.deck.take_setup(setup);
    aircraft.step(&[]);
    let box_ = aircraft.prediction();
    assert_eq!(box_.time, Some(Duration::from_secs(22 * 3_600 + 10 * 60)));
    assert_eq!(box_.date, Some(Date { day: 16, ..DAY }));
    assert_eq!(box_.verdict, Verdict::Available);
    assert_eq!(aircraft.computed(), Verdict::Available);
}

/// [2: SYS-131]
#[test]
fn clr_takes_an_entry_back() {
    let mut aircraft = with(good);
    aircraft.go_to(Field::Waypoint);
    aircraft.step(&[Act::SmallFms(9), Act::Enter]);
    assert!(aircraft.prediction().duplicates.is_some());
    // The window with those of one name goes first, and what is entered then.
    aircraft.step(&[Act::Clear, Act::ClearReleased]);
    let box_ = aircraft.prediction();
    assert_eq!(box_.duplicates, None);
    assert!(matches!(box_.cursor, Some((_, Entry::Name(_)))));
    aircraft.step(&[Act::Clear, Act::ClearReleased]);
    let at_rest = Some((Field::Waypoint, Entry::Nothing));
    assert_eq!(aircraft.prediction().cursor, at_rest);
    assert_eq!(aircraft.prediction().waypoint, End::Here);
    assert_eq!(aircraft.shown().title, "GPS Status");
}
