// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

mod boxes;
mod databases;
mod units;

use core::ops::ControlFlow;
use core::time::Duration;
use std::boxed::Box;
use std::string::String;
use std::vec::Vec;

use avionics_base::navdata::{Edition, Ended, Found, Holds, NavDb, NavDbError};
use avionics_base::readings::{
    Attitude, Display as Report, Message, Quantity, Radio, Range, Reading, Readings, UnitKind, Utc,
};
use avionics_base::step::{Events, HandedOver};
use avionics_base::time::Time;

use super::*;
use crate::chimes::Chime;
use crate::deck::{Deck, Hand};
use crate::multi_function_display::MultiFunctionDisplay;
use crate::softkeys::Display;
use crate::softkeys::levels::Softkey;
use crate::unit::Act;

/// The softkeys of the page, by their slots.
const UNITS: Act = Act::Softkey(4);
const FRAME: Act = Act::Softkey(5);
const DATABASES: Act = Act::Softkey(6);
const TEST: Act = Act::Softkey(9);

fn is<Q: Quantity>(value: f64) -> Reading<Q> {
    Reading::measured(value, Range::new(value - 1.0, value + 1.0).unwrap())
}

/// A database that tells which editions are aboard and nothing else, and may fail behind the last of them.
#[derive(Default)]
pub(super) struct Aboard(pub(super) Vec<Edition<'static>>, Option<NavDbError>);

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
        if let Some(why) = self.1 {
            return Err(why);
        }
        Ok(Found {
            ended: Ended::All,
            left_out: 0,
            covered: true,
        })
    }
}

/// An aircraft in which the crew has opened the page, with what its units say in each step.
pub(super) struct Aircraft {
    deck: Box<Deck>,
    events: Events,
    now: Time,
    pub(super) aboard: Aboard,
    /// The seconds since 1970 that the receiver tells.
    pub(super) utc_s: Option<f64>,
    /// The first unit for the attitude is there.
    lies: bool,
    /// The radios that are heard.
    radios: Vec<(UnitKind, u8)>,
    faults: Vec<(UnitKind, u8, avionics_base::cause::FaultKind)>,
}

impl Aircraft {
    pub(super) fn new() -> Self {
        let mut aircraft = Self {
            deck: Box::default(),
            events: Events::new(),
            now: Time::START,
            aboard: Aboard::default(),
            utc_s: None,
            lies: true,
            radios: [(UnitKind::Com, 1), (UnitKind::Nav, 2)].to_vec(),
            faults: Vec::new(),
        };
        // The group `Aux` is the third after the map, and the page its fifth.
        aircraft.step(&[Act::LargeFms(3), Act::SmallFms(4)]);
        assert_eq!(aircraft.shown().title, "System Status");
        aircraft
    }

    pub(super) fn step(&mut self, acts: &[Act]) {
        self.now = self.now.after(Duration::from_millis(100));
        let now = self.now;
        let radio = Radio {
            active: is(118_000.0),
            ..Radio::default()
        };
        let radios = self.radios.iter();
        let radios: Vec<_> = radios
            .map(|(kind, number)| Message::measured(now, *kind, *number, radio))
            .collect();
        let faults = self.faults.iter().map(|(kind, number, fault)| {
            let fault = Reading::told(*fault);
            Message::measured(
                now,
                *kind,
                *number,
                avionics_base::readings::Report { fault },
            )
        });
        let faults: Vec<_> = faults.collect();
        let level = Attitude {
            pitch: is(0.0),
            bank: is(0.0),
            ..Attitude::default()
        };
        let supply = |number| {
            let report = Report {
                supply: is(28.0),
                ..Report::default()
            };
            Message::measured(now, UnitKind::Display, number, report)
        };
        let utc = self.utc_s.map(|utc| {
            let utc = Utc::of(utc);
            Message::measured(now, UnitKind::SatelliteReceiver, 1, utc)
        });
        let readings = Readings {
            displays: &[supply(1), supply(2)],
            attitude: &[Message::measured(now, UnitKind::Attitude, 1, level)]
                [..usize::from(self.lies)],
            radios: &radios,
            faults: &faults,
            utc: utc.as_slice(),
            ..Readings::NONE
        };
        let on = Display::MultiFunction;
        let hands: Vec<_> = acts.iter().map(|act| Hand { on, act: *act }).collect();
        let handed = HandedOver::new(self.events.last(), &readings);
        let went = self.deck.step(now, handed, &hands, &self.aboard);
        went.unwrap();
    }

    pub(super) fn shown(&self) -> &MultiFunctionDisplay {
        self.deck.multi_function_display().unwrap().unit.shown()
    }

    fn page(&self) -> SystemPage {
        match self.shown().system {
            Some(Page::System(page)) => page,
            other => panic!("the page is not open: {other:?}"),
        }
    }

    fn cursor(&self) -> Option<Cursor> {
        self.page().cursor
    }

    pub(super) fn key(&self, slot: usize) -> Softkey {
        self.shown().softkeys[slot.checked_sub(1).unwrap()].unwrap()
    }

    /// The keys of the page whose bars show on.
    fn lit(&self) -> Vec<&'static str> {
        let keys = [4, 5, 6, 9].map(|slot| self.key(slot));
        let lit = keys.into_iter().filter(|key| key.bar == Some(true));
        lit.map(|key| key.label).collect()
    }
}
