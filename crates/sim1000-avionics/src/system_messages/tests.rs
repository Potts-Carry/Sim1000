// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

mod faults;
mod limits;
mod north;
mod told;
mod window;

use core::num::NonZeroU8;
use std::boxed::Box;
use std::vec::Vec;

use avionics_base::cause::FaultKind;
use avionics_base::memory::Ident;
use avionics_base::navdata::EmptyNavDb;
use avionics_base::readings::{
    self, AirData, Attitude, Degrees, Display as Report, Engine, Failure, Heading, Heard, Message,
    NavSignal, Position, Quantity, Radio, Range, Reading, Readings, State, Transponder, UnitKind,
    Variation,
};
use avionics_base::step::{Events, HandedOver, Happening, Of};
use avionics_base::time::Time;

use super::*;
use crate::deck::{Deck, Hand};
use crate::messages::{Came, Messages};
use crate::softkeys::Display;
use crate::softkeys::levels::{Look, Softkey};
use crate::unit::Act;
use crate::utility::{Kind, Words};

const ALERTS: Act = Act::Softkey(12);
const KHZ: f64 = 110_300.0;

fn is<Q: Quantity>(value: f64) -> Reading<Q> {
    Reading::measured(value, Range::new(value - 1.0, value + 1.0).unwrap())
}

fn at(latitude: f64, longitude: f64) -> Position {
    Position {
        latitude: is(latitude),
        longitude: is(longitude),
        ..Position::default()
    }
}

fn localizer(letters: &str, inbound: f64) -> NavSignal {
    NavSignal {
        khz: is(KHZ),
        heard: Reading::told(Heard::Localizer),
        letters: Reading::told(Ident::new(letters).unwrap()),
        inbound: is(inbound),
        ..NavSignal::default()
    }
}

/// An aircraft whose units all work, and in which the crew has opened the window of the messages.
struct Aircraft {
    deck: Box<Deck>,
    events: Events,
    now: Time,
    volts: f64,
    pitch: Reading<Degrees>,
    heading: Heading,
    air: AirData,
    /// None where there is no receiver.
    position: Option<Position>,
    talks: [bool; 2],
    signals: [NavSignal; 2],
    /// How far magnetic north lies to the east of true north.
    variation: Option<Degrees>,
    transponder: Transponder,
    /// The unit for the attitude reports that it has broken.
    is_broken: bool,
    /// This unit has told nothing since then.
    silent: Option<(UnitKind, u8, Time)>,
}

impl Aircraft {
    fn new() -> Self {
        let mut aircraft = Self {
            deck: Box::default(),
            events: Events::new(),
            now: Time::START,
            volts: 28.0,
            pitch: is(0.0),
            heading: Heading {
                magnetic: Reading::no_data(),
                magnetometer: State::Valid,
            },
            air: AirData {
                mach: is(0.2),
                outside_temperature: is(15.0),
                pressure_altitude: is(4_000.0),
                ..AirData::default()
            },
            position: Some(at(47.0, 8.0)),
            talks: [false; 2],
            signals: [NavSignal::default(); 2],
            variation: None,
            transponder: Transponder {
                is_on: Reading::told(true),
                ..Transponder::default()
            },
            is_broken: false,
            silent: None,
        };
        aircraft.step(&[ALERTS]);
        aircraft
    }

    /// Goes on by a second.
    fn step(&mut self, acts: &[Act]) {
        self.now = self.now.after(Duration::from_secs(1));
        let when = |kind, number| match self.silent {
            Some((silent, of, since)) if (silent, of) == (kind, number) => since,
            _ => self.now,
        };
        let level = Attitude {
            pitch: self.pitch,
            ..Attitude::default()
        };
        let [ahrs, gps] = [UnitKind::Attitude, UnitKind::SatelliteReceiver].map(|kind| (kind, 1));
        let position = self.position.unwrap_or_default();
        let radio = |kind, number: u8| {
            let talks = kind == UnitKind::Com && self.talks[usize::from(number == 2)];
            let radio = Radio {
                active: is(KHZ),
                transmitting: Reading::told(talks),
                ..Radio::default()
            };
            Message::measured(when(kind, number), kind, number, radio)
        };
        let signal = |number: u8| {
            let kind = UnitKind::Nav;
            let hears = self.signals[usize::from(number == 2)];
            Message::measured(when(kind, number), kind, number, hears)
        };
        let supply = |number| {
            let report = Report {
                supply: is(self.volts),
                ..Report::default()
            };
            Message::measured(self.now, UnitKind::Display, number, report)
        };
        let [air, xpdr] = [UnitKind::AirData, UnitKind::Transponder];
        let sensors = UnitKind::EngineInterface;
        let engine = Engine::of(NonZeroU8::MIN);
        let east = |east: Degrees| Variation { east: is(east.0) };
        let variation = self.variation.map(east);
        let variation = variation.map(|is| Message::measured(self.now, gps.0, 1, is));
        let broken = readings::Report {
            fault: Reading::told(FaultKind::Hardware),
        };
        let readings = Readings {
            faults: &[Message::measured(self.now, ahrs.0, 1, broken)]
                [..usize::from(self.is_broken)],
            displays: &[supply(1), supply(2)],
            attitude: &[Message::measured(when(ahrs.0, 1), ahrs.0, 1, level)],
            heading: &[Message::measured(when(ahrs.0, 1), ahrs.0, 1, self.heading)],
            air: &[Message::measured(when(air, 1), air, 1, self.air)],
            position: &[Message::measured(when(gps.0, 1), gps.0, 1, position)]
                [..usize::from(self.position.is_some())],
            radios: &[
                radio(UnitKind::Com, 1),
                radio(UnitKind::Com, 2),
                radio(UnitKind::Nav, 1),
                radio(UnitKind::Nav, 2),
            ],
            signals: &[signal(1), signal(2)],
            engines: &[Message::measured(when(sensors, 1), sensors, 1, engine)],
            transponders: &[Message::measured(when(xpdr, 1), xpdr, 1, self.transponder)],
            variation,
            ..Readings::NONE
        };
        let on = Display::Flight;
        let hands: Vec<_> = acts.iter().map(|act| Hand { on, act: *act }).collect();
        let handed = HandedOver::new(self.events.last(), &readings);
        let went = self.deck.step(self.now, handed, &hands, &EmptyNavDb);
        went.unwrap();
    }

    fn go(&mut self, seconds: u16) {
        for _ in 0..seconds {
            self.step(&[]);
        }
    }

    fn falls_silent(&mut self, kind: UnitKind, number: u8) {
        self.silent = Some((kind, number, self.now));
    }

    fn messages(&self) -> Vec<SystemMessage> {
        let window = self.deck.flight_display().unwrap().unit.shown().alerts();
        let messages = window.unwrap().messages.into_iter().flatten();
        let system = messages.map(|came| match came {
            Came::System(message) => message,
            other => panic!("{other:?}"),
        });
        system.collect()
    }

    /// What the messages in the window are about.
    fn told(&self) -> Vec<About> {
        self.messages().iter().map(|is| is.about).collect()
    }

    /// Whether one of them is about this, whatever stands beside it.
    fn says(&self, about: About) -> bool {
        let window = self.deck.flight_display().unwrap().unit.shown().alerts();
        let mut all = window.unwrap().all();
        all.any(|came| matches!(came, Came::System(message) if message.about == about))
    }

    fn is_open(&self) -> bool {
        let shown = self.deck.flight_display().unwrap().unit.shown();
        shown.alerts().is_some()
    }

    fn key(&self) -> Softkey {
        let shown = self.deck.flight_display().unwrap().unit.shown();
        shown.softkeys[11].unwrap()
    }

    /// Whether the softkey says that one waits.
    fn calls(&self) -> bool {
        self.key().label == "Message"
    }

    /// The crew reads what is in the open window, closes it and opens it again.
    fn reads_all(&mut self) {
        for _ in About::ALL {
            if self.calls() {
                self.step(&[ALERTS]);
            }
        }
        self.step(&[ALERTS]);
        assert!(!self.is_open());
        self.step(&[ALERTS]);
    }
}

/// [2: ANN-343]
#[test]
fn the_crew_reads_of_what_is_over_already_until_it_closes_the_window() {
    let mut aircraft = Aircraft::new();
    let works = aircraft.transponder;
    let tests = Transponder {
        testing: Reading::told(true),
        ..works
    };
    aircraft.step(&[ALERTS]);
    // A cause that lasts no longer makes no message.
    aircraft.transponder = tests;
    aircraft.go(3);
    aircraft.transponder = works;
    aircraft.go(5);
    assert!(!aircraft.is_open() && !aircraft.calls());
    for _ in 0..2 {
        aircraft.transponder = tests;
        aircraft.go(3);
        assert!(!aircraft.calls());
        aircraft.go(1);
        assert!(aircraft.calls());
        // It waits for the crew, also when its cause is gone.
        aircraft.transponder = works;
        aircraft.go(10);
        assert!(!aircraft.is_open() && aircraft.calls());
        aircraft.step(&[ALERTS]);
        for _ in 0..5 {
            assert_eq!(aircraft.told(), [About::TransponderTests]);
            assert!(!aircraft.calls());
            aircraft.go(1);
        }
        aircraft.step(&[ALERTS]);
        assert!(!aircraft.is_open());
        aircraft.step(&[ALERTS]);
        assert_eq!(aircraft.told(), []);
        aircraft.step(&[ALERTS]);
    }
}

/// [2: ANN-343 normal]
#[test]
fn a_message_that_was_read_stays_as_long_as_its_cause() {
    let mut aircraft = Aircraft::new();
    let off = |is_testing| Transponder {
        is_on: Reading::told(true),
        testing: Reading::told(is_testing),
        ..Transponder::default()
    };
    aircraft.transponder = off(true);
    aircraft.go(4);
    for _ in 0..3 {
        aircraft.reads_all();
        assert_eq!(aircraft.told(), [About::TransponderTests]);
        assert!(!aircraft.calls());
    }
    // A cause that comes back while the window still shows the message is a new one.
    aircraft.transponder = off(false);
    aircraft.go(1);
    aircraft.transponder = off(true);
    aircraft.go(4);
    assert_eq!(aircraft.told(), [About::TransponderTests]);
    assert!(aircraft.calls());
    // One that was read goes with its cause when the window is closed.
    aircraft.step(&[ALERTS]);
    aircraft.step(&[ALERTS]);
    let is_marked = |aircraft: &Aircraft| aircraft.key().look == Look::Marked;
    assert!(!aircraft.is_open() && is_marked(&aircraft));
    aircraft.transponder = off(false);
    aircraft.go(1);
    assert!(!is_marked(&aircraft));
}

/// [2: ANN-330] [2: ANN-345] [2: ANN-343 failure]
#[test]
fn a_silent_unit_leaves_a_failed_path_until_the_power_goes() {
    use About::{
        NoAirspeed, NoAltitudeSent, NoPositionSent, NoSatellites, PathFailed, RadioSilent,
        ReceiverFailed,
    };
    let cases: [(UnitKind, u8, &[About]); 8] = [
        (UnitKind::Attitude, 1, &[]),
        (UnitKind::AirData, 1, &[NoAirspeed, NoAltitudeSent]),
        (
            UnitKind::SatelliteReceiver,
            1,
            &[NoSatellites, ReceiverFailed, NoPositionSent],
        ),
        (UnitKind::Com, 2, &[]),
        (UnitKind::Nav, 1, &[RadioSilent(Which::First)]),
        (UnitKind::Nav, 2, &[RadioSilent(Which::Second)]),
        (UnitKind::Transponder, 1, &[About::Transponder]),
        (UnitKind::EngineInterface, 1, &[]),
    ];
    for (kind, number, its) in cases {
        let mut aircraft = Aircraft::new();
        aircraft.go(3);
        aircraft.falls_silent(kind, number);
        aircraft.go(9);
        let all = [its, &[PathFailed]].concat();
        assert_eq!(aircraft.told(), all, "{kind:?} {number}");
        aircraft.silent = None;
        aircraft.go(5);
        for _ in 0..3 {
            aircraft.reads_all();
            assert_eq!(aircraft.told(), [PathFailed], "{kind:?} {number}");
        }
        aircraft.volts = 0.0;
        aircraft.go(1);
        aircraft.volts = 28.0;
        aircraft.step(&[ALERTS]);
        aircraft.go(5);
        assert_eq!(aircraft.told(), [], "{kind:?} {number}");
    }
}

/// [2: ANN-343 invalid]
#[test]
fn what_was_never_told_is_not_lost() {
    let mut aircraft = Aircraft::new();
    aircraft.position = None;
    aircraft.air = AirData::default();
    // The first step has told them already. After another flight they count as never told.
    let event = aircraft
        .events
        .happen(aircraft.now, Of::Deck, Happening::Rewind);
    aircraft.deck.hear(&event).unwrap();
    aircraft.go(10);
    assert_eq!(aircraft.told(), []);
    aircraft.position = Some(at(47.0, 8.0));
    aircraft.go(1);
    aircraft.position = Some(Position::default());
    aircraft.go(4);
    let of_position = [
        About::NoSatellites,
        About::PoorCoverage,
        About::NoPositionSent,
    ];
    assert_eq!(aircraft.told(), of_position);
}

/// Where all directions count from true north, the course of the localizer does too. Without the variation there is
/// none.
///
/// [2: ANN-083] [2: SYS-448]
#[test]
fn the_message_of_the_course_counts_from_the_north_that_is_set() {
    let mut aircraft = Aircraft::new();
    let mut setup = *aircraft.deck.setup();
    setup.units.north = North::True;
    aircraft.deck.take_setup(setup);
    aircraft.signals[0] = localizer("IABC", 45.4);
    for (variation, course) in [(None, None), (Some(Degrees(5.0)), Some(50))] {
        aircraft.variation = variation;
        aircraft.go(4);
        let [message] = aircraft.messages()[..] else {
            panic!("{:?}", aircraft.messages());
        };
        assert_eq!(message.localizer.unwrap().course, course);
    }
}

/// [2: ANN-083 invalid]
#[test]
fn the_message_of_the_course_names_its_localizer_and_waits_anew_for_another() {
    let mut aircraft = Aircraft::new();
    aircraft.signals[0] = localizer("IABC", 45.4);
    aircraft.go(4);
    let named = |aircraft: &Aircraft| {
        let [message] = aircraft.messages()[..] else {
            panic!("{:?}", aircraft.messages());
        };
        message.localizer
    };
    let is = |letters: &str, course| {
        let letters = Ident::new(letters).unwrap();
        let course = Some(course);
        Some(Localizer { letters, course })
    };
    assert_eq!(named(&aircraft), is("IABC", 45));
    aircraft.step(&[ALERTS]);
    aircraft.go(2);
    assert!(!aircraft.calls());
    aircraft.signals[0] = localizer("IXYZ", 359.6 - 180.0);
    aircraft.go(1);
    assert_eq!(named(&aircraft), is("IXYZ", 180));
    assert!(aircraft.calls());
    // Without its letters nobody knows which it is, and with the right course there is nothing to say.
    aircraft.signals[0].letters = Reading::no_data();
    aircraft.reads_all();
    assert_eq!(aircraft.told(), []);
    aircraft.signals[0] = localizer("IXYZ", 180.0);
    aircraft.go(4);
    assert_eq!(aircraft.told(), [About::CheckCourse(Which::First)]);
    let turned = Act::SelectCourse {
        nav: 1,
        degrees: 180,
    };
    aircraft.step(&[turned]);
    aircraft.reads_all();
    assert_eq!(aircraft.told(), []);
}

/// [2: ANN-344]
#[test]
fn the_messages_have_an_order() {
    let mut aircraft = Aircraft::new();
    aircraft.position = Some(Position {
        is_vouched_for: Reading::told(false),
        ..at(47.0, 8.0)
    });
    aircraft.transponder.testing = Reading::told(true);
    aircraft.heading.magnetometer = State::Failed(Failure::Told);
    aircraft.air.mach = Reading::no_data();
    aircraft.talks = [true, false];
    aircraft.falls_silent(UnitKind::Com, 2);
    aircraft.go(36);
    let all = [
        About::Magnetometer,
        About::NoAirspeed,
        About::NotSure,
        About::KeyStuck(Which::First),
        About::TransponderTests,
        About::PathFailed,
    ];
    assert_eq!(aircraft.told(), all);
    // Those of the crew are below, and that of the timer is the last.
    let mut messages = Messages::default();
    messages.timer_expires();
    let words = Words::new("CALL").unwrap();
    messages.scheduler.say(0, words);
    let second = Duration::from_secs(1);
    messages.scheduler.set(0, |set| {
        set.kind = Kind::OneTime;
        set.timer = Some(second);
    });
    messages.scheduler.step(second, None);
    messages.system.notices = [Some(Notice::Waits); MOST];
    let mut faults = crate::faults::all();
    let fault = faults.next().unwrap();
    messages.system.hear(&Faults::of(|is| is == fault));
    let came: Vec<_> = messages.came().collect();
    let (system, others) = came.split_at(MOST);
    assert!(system.iter().all(|came| matches!(came, Came::System(_))));
    let number = 1;
    assert_eq!(
        others,
        [
            Came::Fault(fault),
            Came::Scheduled { number, words },
            Came::TimerExpired
        ]
    );
}
