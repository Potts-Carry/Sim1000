// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The sign of a reply, from what the transponder says to what stands on the screen.

use avionics_base::navdata::EmptyNavDb;
use avionics_base::readings::{self, Message, Reading, Readings, UnitKind};
use avionics_base::step::{Events, HandedOver};
use avionics_base::time::{STEP, Time};
use avionics_base::transponder::{Code, Mode};
use sim1000_avionics::deck::Deck;

use super::*;
use crate::seen::{At, near};

/// A deck that hears of its transponder.
struct Heard {
    deck: Box<Deck>,
    now: Time,
}

impl Heard {
    /// Goes on by a step in which the transponder says whether it replies, and tells the white words of
    /// its box.
    fn step(&mut self, replying: bool) -> Vec<(String, At)> {
        self.now = self.now.after(STEP);
        let has = readings::Transponder {
            code: Code::new(0o1200).map_or(Reading::no_data(), Reading::told),
            mode: Reading::told(Mode::Altitude),
            replying: Reading::told(replying),
            ..readings::Transponder::default()
        };
        let readings = Readings {
            transponders: &[Message::measured(self.now, UnitKind::Transponder, 1, has)],
            ..Readings::NONE
        };
        let handed = HandedOver::new(Events::new().last(), &readings);
        self.deck.step(self.now, handed, &[], &EmptyNavDb).unwrap();
        let shown = *self.deck.flight_display().unwrap().unit.shown();
        let seen = instrument(&shown, 11);
        texts(&seen, WHITE)
    }
}

/// [2: CNS-131]
#[test]
fn a_white_letter_stands_for_a_moment_at_each_reply() {
    let mut heard = Heard {
        deck: Box::default(),
        now: Time::START,
    };
    // The reply field is in the lower line of the box, at the right of the mode.
    let is_there = |words: Vec<(String, At)>| {
        let reply = words.into_iter().find(|(word, _)| word == "R");
        reply.is_some_and(|(_, at)| {
            assert!(near(at, [885.3, 724.6]), "{at:?}");
            true
        })
    };
    assert!(!is_there(heard.step(false)));
    for _ in 0..2 {
        assert!(is_there(heard.step(true)));
        // Half a second, after which it is gone until the next reply.
        let mut steps = 0_u32;
        while is_there(heard.step(false)) {
            steps = steps.wrapping_add(1);
            assert!(steps < 100);
        }
        assert!(steps > 0);
    }
}
