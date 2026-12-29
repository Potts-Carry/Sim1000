// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A code that is being entered: with the softkeys one digit after the other, or with the knob two at a time.

use core::time::Duration;

use avionics_base::time::Time;
use avionics_base::transponder::Code;

use super::{DIGITS, Panel, Shared};
use crate::unit::Act;

/// The most time from one digit to the next: 02177-03b#s4-4-entering-a-transponder-code-with-softkeys.
/// For the knob the guide has none. That it is the same there is assumed, requirement CNS-201.
const NEXT_DIGIT: Duration = Duration::from_secs(10);
/// A whole code takes effect after so long: the same place, and that for the knob.
const BY_SOFTKEYS: Duration = Duration::from_secs(5);
const BY_KNOB: Duration = Duration::from_secs(10);

/// How many values two digits have, of which each is from 0 to 7.
const VALUES: i16 = 64;
const DIGIT_VALUES: i16 = 8;

/// Two digits of the code, which the knob enters at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Pair {
    /// The first and the second.
    First,
    /// The third and the fourth.
    Last,
}

/// What a code is entered with. One that was begun with the one is not completed with the other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum With {
    Softkeys,
    /// The knob, whose cursor is on this pair.
    Knob(Pair),
}

/// A code that is being entered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Entry {
    pub(super) digits: [Option<u8>; 4],
    /// When a hand was on it last.
    last: Time,
    with: With,
}

impl Entry {
    /// The code, once it has four digits.
    fn code(&self) -> Option<Code> {
        let [first, second, third, fourth] = self.digits;
        Code::from_digits([first?, second?, third?, fourth?])
    }

    /// The pair on which the cursor of the knob is.
    const fn cursor(&self) -> Option<Pair> {
        match self.with {
            With::Softkeys => None,
            With::Knob(pair) => Some(pair),
        }
    }

    /// Goes on `clicks` from these two digits. Past the last value comes the first one again.
    fn turn(&mut self, pair: Pair, clicks: i8) {
        let [a, b, c, d] = &mut self.digits;
        let (high, low) = match pair {
            Pair::First => (a, b),
            Pair::Last => (c, d),
        };
        let of = |digit: Option<u8>| i16::from(digit.unwrap_or(0));
        let value = of(*high)
            .saturating_mul(DIGIT_VALUES)
            .saturating_add(of(*low));
        let next = value.saturating_add(i16::from(clicks)).rem_euclid(VALUES);
        *high = u8::try_from(next.div_euclid(DIGIT_VALUES)).ok();
        *low = u8::try_from(next.rem_euclid(DIGIT_VALUES)).ok();
    }
}

impl Panel {
    /// Goes on to `now`, at which the level `open` is: ends an entry that has waited too long, and asks
    /// for a code that is whole.
    pub(crate) fn advance(&mut self, now: Time, open: &str, shared: &mut Shared) {
        self.leave(open);
        let Some(entry) = &mut self.entry else {
            return;
        };
        // When the clock was set back the time begins anew.
        entry.last = entry.last.min(now);
        let waited = now.since(entry.last).unwrap_or_default();
        let takes_effect = match entry.with {
            With::Softkeys => BY_SOFTKEYS,
            With::Knob(_) => BY_KNOB,
        };
        match entry.code() {
            _ if shared.says.is_none() => self.entry = None,
            Some(code) if waited >= takes_effect => {
                shared.ask_code(now, code);
                self.entry = None;
            }
            None if waited > NEXT_DIGIT => self.entry = None,
            _ => {}
        }
    }

    /// Cancels an entry that lacks digits when their level is left. One that is whole goes on. The knob then
    /// works the windows again.
    pub(super) fn leave(&mut self, open: &str) {
        self.has_knob &= open == DIGITS;
        self.entry = self
            .entry
            .filter(|entry| open == DIGITS || entry.code().is_some());
    }

    /// Has the knob work the code, as after the softkey for its digits.
    pub(crate) const fn take_knob(&mut self) {
        self.has_knob = true;
    }

    /// Gives the knob to a window that the crew opens. An entry with it ends as if its level were left.
    pub(crate) fn release_knob(&mut self) {
        self.has_knob = false;
        self.entry = self
            .entry
            .filter(|entry| entry.cursor().is_none() || entry.code().is_some());
    }

    /// Does what the knob and the keys beside it do to a code. False: they are not for it, but for a window.
    pub(crate) fn work(&mut self, act: Act, now: Time, shared: &mut Shared) -> bool {
        match act {
            Act::Clear | Act::PushFms => self.cancel(),
            Act::Enter => self.complete(now, shared),
            Act::SmallFms(clicks) => {
                self.with_knob(now, shared, |entry, pair| entry.turn(pair, clicks))
            }
            Act::LargeFms(clicks) => self.with_knob(now, shared, |entry, _| {
                let pair = if clicks > 0 { Pair::Last } else { Pair::First };
                entry.with = With::Knob(pair);
            }),
            _ => false,
        }
    }

    /// Whether there is a code that the softkeys have no part in, as it was entered with the knob.
    pub(super) fn is_by_knob(&self) -> bool {
        self.entry.is_some_and(|entry| entry.cursor().is_some())
    }

    /// The digits on which the cursor is while the knob enters a code.
    pub(super) fn cursor(&self) -> Option<Pair> {
        self.entry.filter(|_| self.has_knob)?.cursor()
    }

    /// Cancels an entry that is not complete, so that the former code is there again. That with the softkeys
    /// is complete with its fourth digit, that with the knob when it takes effect. False: there is none.
    fn cancel(&mut self) -> bool {
        let is_open =
            self.cursor().is_some() || self.entry.is_some_and(|entry| entry.code().is_none());
        self.entry = self.entry.filter(|_| !is_open);
        is_open
    }

    /// Asks for the code that was entered with the knob, once it is whole.
    fn complete(&mut self, now: Time, shared: &mut Shared) -> bool {
        let is_turned = self.cursor().is_some();
        if is_turned && let Some(code) = self.entry.and_then(|entry| entry.code()) {
            shared.ask_code(now, code);
            self.entry = None;
        }
        is_turned
    }

    /// Turns the knob at an entry of its own, which begins with the first pair of the code that is there. The
    /// other pair begins so when the cursor comes to it. A code of the softkeys stays as it is.
    fn with_knob(
        &mut self,
        now: Time,
        shared: &Shared,
        turn: impl FnOnce(&mut Entry, Pair),
    ) -> bool {
        let Some(set) = shared.set().filter(|_| self.has_knob) else {
            return false;
        };
        let [first, second, third, fourth] = set.code.map_or([0; 4], Code::digits).map(Some);
        let entry = self.entry.get_or_insert(Entry {
            digits: [first, second, None, None],
            last: now,
            with: With::Knob(Pair::First),
        });
        if let With::Knob(pair) = entry.with {
            turn(entry, pair);
            entry.last = now;
        }
        if let With::Knob(Pair::Last) = entry.with {
            let [_, _, high, low] = &mut entry.digits;
            *high = high.or(third);
            *low = low.or(fourth);
        }
        true
    }

    /// Enters one more digit with a softkey. After the fourth there is no place for another.
    pub(super) fn enter(&mut self, digit: u8, now: Time) {
        let entry = self.entry.get_or_insert(Entry {
            digits: [None; 4],
            last: now,
            with: With::Softkeys,
        });
        if let Some(next) = entry.digits.iter_mut().find(|digit| digit.is_none()) {
            *next = Some(digit);
            entry.last = now;
        }
    }

    /// Takes the last digit of an entry back.
    pub(super) fn step_back(&mut self, now: Time) {
        if let Some(entry) = &mut self.entry {
            let last = entry.digits.iter_mut().rev().find(|digit| digit.is_some());
            if let Some(last) = last {
                *last = None;
            }
            entry.last = now;
        }
    }
}
