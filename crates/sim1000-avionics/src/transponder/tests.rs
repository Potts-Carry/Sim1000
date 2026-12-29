// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use avionics_base::navdata::EmptyNavDb;
use avionics_base::readings::{Display as Supply, Failure, Message, Range, Reading, Volts};
use avionics_base::step::{Events, HandedOver, Happening, Of};
use avionics_base::time::STEP;
use std::boxed::Box;
use std::vec::Vec;

use super::*;
use crate::deck::{Deck, Hand};
use crate::softkeys::Display;
use crate::softkeys::levels::{Look, Softkey};
use crate::unit::Act;

mod cancel;
mod ident;
mod knob;
mod off_and_test;
mod vfr;

/// The times of the requirements, in words of their own: a wrong one in the code is to be seen.
const IDENTIFIES: Duration = Duration::from_secs(18);
const REPLIES: Duration = Duration::from_millis(500);
const NEXT_DIGIT: Duration = Duration::from_secs(10);
const TAKES_EFFECT: Duration = Duration::from_secs(5);

/// The slots of the keys.
const XPDR: u8 = 8;
const STANDBY: u8 = 3;
const ON: u8 = 4;
const ALTITUDE: u8 = 5;
const VFR: u8 = 7;
const CODE: u8 = 8;
const IDENTIFY: u8 = 9;
const BKSP: u8 = 10;
const BACK: u8 = 11;

/// The slot of a digit.
const fn digit(digit: u8) -> u8 {
    digit.saturating_add(1)
}

fn code(number: u16) -> Code {
    Code::new(number).unwrap()
}

/// The deck, and a transponder that does what it is told or not.
struct Flight {
    deck: Box<Deck>,
    events: Events,
    now: Time,
    has: readings::Transponder,
    on_ground: Reading<bool>,
    /// Whether it does what it is asked for.
    obeys: bool,
    /// What the flight display has for a supply.
    volts: f64,
    /// Everything that was asked for.
    asked: Vec<Squawk>,
}

impl Flight {
    fn new() -> Self {
        let mut flight = Self {
            deck: Box::default(),
            events: Events::new(),
            now: Time::START,
            has: readings::Transponder {
                code: Reading::told(code(0o4521)),
                mode: Reading::told(Mode::Altitude),
                ..readings::Transponder::default()
            },
            on_ground: Reading::told(false),
            obeys: true,
            volts: 28.0,
            asked: Vec::new(),
        };
        flight.press(&[]);
        flight
    }

    /// Takes a step in which these softkeys are pressed.
    fn press(&mut self, slots: &[u8]) {
        let hand = |slot: &u8| Hand {
            on: Display::Flight,
            act: Act::Softkey(*slot),
        };
        let hands: Vec<_> = slots.iter().map(hand).collect();
        self.work(&hands);
    }

    /// Takes a step in which this is done.
    fn work(&mut self, hands: &[Hand]) {
        self.now = self.now.after(STEP);
        let now = self.now;
        let supply = Supply {
            supply: Reading::<Volts>::measured(self.volts, Range::new(0.0, 40.0).unwrap()),
            ..Supply::default()
        };
        let displays = [Message::measured(now, UnitKind::Display, 1, supply)];
        let transponders = [Message::measured(now, UNIT.kind, UNIT.number, self.has)];
        let airframe = Airframe {
            on_ground: self.on_ground,
            ..Airframe::default()
        };
        let readings = Readings {
            displays: &displays,
            transponders: &transponders,
            airframe: Some(Message::measured(now, UnitKind::Airframe, 1, airframe)),
            ..Readings::NONE
        };
        let handed = HandedOver::new(self.events.last(), &readings);
        self.deck.step(now, handed, hands, &EmptyNavDb).unwrap();
        if let Some(squawk) = self.deck.squawks() {
            self.asked.push(squawk);
            if self.obeys {
                self.has.code = squawk.code.map_or(self.has.code, Reading::told);
                self.has.mode = squawk.mode.map_or(self.has.mode, Reading::told);
            }
        }
    }

    /// Takes as many steps as there are in this time.
    fn wait(&mut self, time: Duration) {
        for _ in 0..time.as_micros().div_euclid(STEP.as_micros()) {
            self.press(&[]);
        }
    }

    /// Goes from the first level to the digits.
    fn digits(&mut self, digits: &[u8]) {
        self.press(&[XPDR]);
        self.press(&[CODE]);
        for one in digits {
            self.press(&[digit(*one)]);
        }
    }

    fn status(&self) -> TransponderStatus {
        self.deck
            .flight_display()
            .unwrap()
            .unit
            .shown()
            .transponder
            .unwrap()
    }

    /// The digits in the box, with 9 for one that is missing.
    fn shows(&self) -> [u8; 4] {
        self.status().code.map(|digit| digit.unwrap_or(9))
    }

    fn key(&self, slot: u8) -> Softkey {
        let row = self.deck.flight_display().unwrap().unit.shown().softkeys;
        row[usize::from(slot.saturating_sub(1))].unwrap()
    }

    /// The codes that were asked for.
    fn codes(&self) -> Vec<u16> {
        let codes = self.asked.iter().filter_map(|squawk| squawk.code);
        codes.map(Code::get).collect()
    }
}

/// [2: SYS-202] [2: SYS-203] [2: SYS-204] [2: SYS-205] [2: CNS-119] [2: CNS-126] [2: CNS-128]
/// [2: CNS-130]
#[test]
fn a_key_chooses_its_mode_and_its_bar_shows_it() {
    let mut flight = Flight::new();
    flight.press(&[XPDR]);
    let modes = [
        (STANDBY, Mode::Standby),
        (ON, Mode::On),
        (ALTITUDE, Mode::Altitude),
    ];
    for (slot, mode) in modes {
        flight.asked.clear();
        flight.press(&[slot]);
        let asked = Squawk {
            mode: Some(mode),
            ..Squawk::nothing(UNIT)
        };
        assert_eq!(flight.asked, [asked]);
        assert_eq!(flight.status().mode, ShownMode::Mode(mode));
        for (other, _) in modes {
            assert_eq!(flight.key(other).bar, Some(other == slot));
        }
        // The keys stay for another choice.
        assert_eq!(flight.key(BACK).label, "Back");
    }
}

/// [2: SYS-206] [2: CNS-132]
#[test]
fn visual_takes_its_code_at_once_and_gives_the_former_one_back() {
    let mut flight = Flight::new();
    flight.press(&[XPDR]);
    assert_eq!(flight.key(VFR).bar, Some(false));
    flight.press(&[VFR]);
    assert_eq!(flight.codes(), [0o1200]);
    assert_eq!(flight.shows(), [1, 2, 0, 0]);
    assert_eq!(flight.key(VFR).bar, Some(true));
    flight.press(&[VFR]);
    assert_eq!(flight.codes(), [0o1200, 0o4521]);
    // Nobody knows a former code of one that begins with this one.
    let mut flight = Flight {
        deck: Box::default(),
        events: Events::new(),
        now: Time::START,
        has: readings::Transponder {
            code: Reading::told(Code::VISUAL),
            mode: Reading::told(Mode::Altitude),
            ..readings::Transponder::default()
        },
        on_ground: Reading::told(false),
        obeys: true,
        volts: 28.0,
        asked: Vec::new(),
    };
    flight.press(&[]);
    flight.press(&[XPDR]);
    flight.press(&[VFR]);
    assert_eq!(flight.asked, []);
}

/// [2: SYS-207] [2: CNS-120] [2: CNS-134]
#[test]
fn a_code_takes_effect_five_seconds_after_its_fourth_digit() {
    let mut flight = Flight::new();
    flight.digits(&[0, 7, 1]);
    assert_eq!(flight.shows(), [0, 7, 1, 9]);
    flight.press(&[digit(6)]);
    flight.wait(TAKES_EFFECT - STEP);
    assert_eq!(flight.asked, []);
    assert_eq!(flight.shows(), [0, 7, 1, 6]);
    flight.press(&[]);
    assert_eq!(flight.codes(), [0o0716]);
    flight.wait(NEXT_DIGIT);
    assert_eq!(flight.codes(), [0o0716]);
    assert_eq!(flight.shows(), [0, 7, 1, 6]);
}

/// [2: CNS-133]
#[test]
fn more_than_ten_seconds_between_two_digits_cancel_the_entry() {
    let mut flight = Flight::new();
    flight.digits(&[1, 2]);
    flight.wait(NEXT_DIGIT);
    assert_eq!(flight.shows(), [1, 2, 9, 9]);
    flight.press(&[]);
    assert_eq!(flight.shows(), [4, 5, 2, 1]);
    // Each digit begins the time anew.
    let mut flight = Flight::new();
    flight.digits(&[1, 2]);
    flight.wait(NEXT_DIGIT - STEP);
    flight.press(&[digit(3)]);
    flight.wait(NEXT_DIGIT);
    assert_eq!(flight.shows(), [1, 2, 3, 9]);
    flight.press(&[]);
    assert_eq!(flight.shows(), [4, 5, 2, 1]);
    flight.wait(NEXT_DIGIT);
    assert_eq!(flight.asked, []);
}

/// [2: SYS-209] [2: CNS-121]
#[test]
fn the_key_back_a_space_takes_the_digits_away_one_by_one() {
    let mut flight = Flight::new();
    flight.digits(&[1, 2, 3, 4]);
    // The last step before the code takes effect.
    flight.wait(TAKES_EFFECT - 2 * STEP);
    flight.press(&[BKSP]);
    assert_eq!(flight.shows(), [1, 2, 3, 9]);
    // A code that lacks a digit does not take effect.
    flight.wait(TAKES_EFFECT);
    assert_eq!(flight.asked, []);
    flight.press(&[BKSP, BKSP]);
    assert_eq!(flight.shows(), [1, 9, 9, 9]);
    flight.press(&[digit(7), digit(7), digit(7), digit(5)]);
    assert_eq!(flight.shows(), [1, 7, 7, 7], "there is no fifth digit");
    flight.wait(TAKES_EFFECT);
    assert_eq!(flight.codes(), [0o1777]);
}

/// [2: SYS-154] [2: CNS-122] [2: CNS-197]
#[test]
fn back_cancels_a_code_that_lacks_digits_and_no_other() {
    let mut flight = Flight::new();
    flight.digits(&[1, 2, 3]);
    flight.press(&[BACK]);
    assert_eq!(flight.key(CODE).label, "Code");
    assert_eq!(flight.shows(), [4, 5, 2, 1]);
    flight.press(&[CODE, digit(1), digit(2), digit(3), digit(4)]);
    flight.press(&[BACK, BACK]);
    assert_eq!(flight.key(XPDR).label, "XPDR");
    assert_eq!(flight.shows(), [1, 2, 3, 4]);
    flight.wait(TAKES_EFFECT);
    assert_eq!(flight.codes(), [0o1234]);
}

#[test]
fn visual_ends_an_entry_and_a_mode_does_not() {
    let mut flight = Flight::new();
    flight.digits(&[1, 2, 3, 4]);
    flight.press(&[BACK, ON]);
    assert_eq!(flight.shows(), [1, 2, 3, 4]);
    flight.press(&[VFR]);
    flight.wait(NEXT_DIGIT);
    assert_eq!(flight.codes(), [0o1200]);
}

/// [2: SYS-157] [2: SYS-208] [2: CNS-124] [2: CNS-138] [2: CNS-139]
#[test]
fn the_identification_is_asked_for_once_and_shown_for_eighteen_seconds() {
    for way in [&[][..], &[XPDR], &[XPDR, CODE]] {
        let mut flight = Flight::new();
        flight.press(way);
        assert_eq!(flight.key(IDENTIFY).label, "Ident");
        flight.press(&[IDENTIFY]);
        assert_eq!(flight.key(XPDR).label, "XPDR", "{way:?}");
        assert_eq!(flight.key(BACK).label, "Nearest", "{way:?}");
        flight.wait(IDENTIFIES - STEP);
        assert!(flight.status().identifies);
        flight.press(&[]);
        assert!(!flight.status().identifies);
        let ident = Squawk {
            ident: true,
            ..Squawk::nothing(UNIT)
        };
        assert_eq!(flight.asked, [ident], "{way:?}");
    }
}

/// [2: CNS-127]
#[test]
fn on_standby_there_is_no_identification() {
    let mut flight = Flight::new();
    flight.press(&[IDENTIFY]);
    flight.press(&[XPDR]);
    flight.asked.clear();
    flight.press(&[STANDBY, IDENTIFY]);
    assert_eq!(flight.key(IDENTIFY).look, Look::Subdued);
    assert_eq!(flight.key(STANDBY).label, "Standby", "it stays there");
    assert!(flight.asked.iter().all(|squawk| !squawk.ident));
    assert!(!flight.status().identifies);
    // What was begun before does not go on afterwards.
    flight.press(&[]);
    flight.press(&[ALTITUDE]);
    assert!(!flight.status().identifies);
}

#[test]
fn a_transponder_that_has_failed_or_says_nothing_is_not_asked() {
    let nothing = readings::Transponder::default();
    let failed = readings::Transponder {
        code: Reading::failed(Failure::Told),
        ..Flight::new().has
    };
    for has in [nothing, failed] {
        let mut flight = Flight::new();
        flight.digits(&[1, 2, 3, 4]);
        flight.has = has;
        flight.press(&[]);
        let shown = flight.deck.flight_display().unwrap().unit.shown();
        assert_eq!(shown.transponder, None);
        assert_eq!(flight.key(digit(3)).look, Look::Subdued);
        flight.wait(TAKES_EFFECT);
        flight.press(&[BACK]);
        flight.press(&[STANDBY, VFR, IDENTIFY]);
        assert_eq!(flight.asked, []);
        // The code that was begun before does not come back with it.
        flight.has = Flight::new().has;
        flight.press(&[]);
        assert_eq!(flight.shows(), [4, 5, 2, 1]);
    }
}

#[test]
fn what_it_does_not_do_is_shown_for_a_second() {
    let mut flight = Flight::new();
    flight.obeys = false;
    flight.press(&[XPDR]);
    flight.press(&[VFR, STANDBY]);
    flight.wait(PATIENCE - STEP);
    assert_eq!(flight.shows(), [1, 2, 0, 0]);
    assert_eq!(flight.status().mode, ShownMode::Mode(Mode::Standby));
    flight.press(&[]);
    assert_eq!(flight.shows(), [4, 5, 2, 1]);
    assert_eq!(flight.status().mode, ShownMode::Mode(Mode::Altitude));
    assert_eq!(flight.asked.len(), 1, "it is not asked again");
}

#[test]
fn the_sign_of_a_reply_stays_for_half_a_second() {
    let mut flight = Flight::new();
    flight.has.replying = Reading::told(true);
    flight.press(&[]);
    flight.has.replying = Reading::told(false);
    flight.wait(REPLIES - STEP);
    assert!(flight.status().replies);
    flight.press(&[]);
    assert!(!flight.status().replies);
}

#[test]
fn it_is_on_the_ground_when_the_wheels_or_the_transponder_say_so() {
    let mut flight = Flight::new();
    let cases = [
        (Reading::told(true), Working::Altitude, true),
        (Reading::told(false), Working::Ground, true),
        (Reading::told(false), Working::Altitude, false),
        (Reading::no_data(), Working::Altitude, false),
    ];
    for (wheels, working, on_ground) in cases {
        flight.on_ground = wheels;
        flight.has.working = Reading::told(working);
        flight.press(&[]);
        let shown = flight.status().on_ground;
        assert_eq!(shown, on_ground, "{wheels:?} {working:?}");
    }
}

#[test]
fn a_display_without_power_loses_the_digits_and_not_the_former_code() {
    let mut flight = Flight::new();
    flight.press(&[XPDR]);
    flight.press(&[VFR]);
    flight.press(&[CODE, digit(3), digit(3), digit(3), digit(3)]);
    flight.volts = 0.0;
    flight.press(&[]);
    assert!(flight.deck.flight_display().is_none());
    flight.volts = 28.0;
    flight.wait(TAKES_EFFECT);
    assert_eq!(flight.codes(), [0o1200]);
    flight.press(&[XPDR]);
    flight.press(&[VFR]);
    assert_eq!(flight.codes(), [0o1200, 0o4521]);
}

#[test]
fn what_was_begun_before_an_event_does_not_come_after_it() {
    let mut flight = Flight::new();
    flight.obeys = false;
    flight.press(&[XPDR, CODE, digit(1), digit(1), digit(1), digit(1)]);
    flight.press(&[BACK, STANDBY]);
    let (now, what) = (flight.now, Happening::Rewind);
    let event = flight.events.happen(now, Of::Deck, what);
    flight.deck.hear(&event).unwrap();
    assert_eq!(flight.deck.squawks(), None);
    flight.asked.clear();
    flight.press(&[]);
    assert_eq!(flight.status().mode, ShownMode::Mode(Mode::Altitude));
    assert_eq!(flight.shows(), [4, 5, 2, 1]);
    flight.wait(TAKES_EFFECT);
    assert_eq!(flight.asked, []);
}

/// A key that is held on the one display and a code that is entered on the other: an event ends both.
#[test]
fn an_event_ends_the_held_key_and_the_entry_together() {
    for happens in [false, true] {
        let mut flight = Flight::new();
        flight.digits(&[1, 2, 3, 4]);
        let on = Display::MultiFunction;
        flight.work(&[Act::LargeFms(3), Act::Clear].map(|act| Hand { on, act }));
        if happens {
            let event = flight
                .events
                .happen(flight.now, Of::Deck, Happening::Rewind);
            flight.deck.hear(&event).unwrap();
        }
        flight.wait(TAKES_EFFECT.max(crate::multi_function_unit::HELD));
        let right = flight.deck.multi_function_display().unwrap().unit.shown();
        let is_on_the_map = right.group == crate::pages::Group::Map;
        assert_eq!(
            (is_on_the_map, flight.codes().len()),
            if happens { (false, 0) } else { (true, 1) }
        );
    }
}
