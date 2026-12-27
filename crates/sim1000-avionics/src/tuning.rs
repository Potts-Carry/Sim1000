// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The knobs and the transfer keys of the radios.
//!
//! What a radio has and what it was asked for is the core's: [`Tunable`]. Which of them a hand tunes, and how,
//! is said here.
//!
//! Both displays tune the same radios, so that this works when either of them has no power.
//!
//! Not here yet: the volume, and the channels of 8.33 kHz between those of 25.

use core::time::Duration;

use avionics_base::memory::Ident;
use avionics_base::readings::{Kilohertz, Readings, Unit, UnitKind};
use avionics_base::time::Time;
use avionics_base::tuning::{Channels, Tunable, Tune};

use crate::navigation_source::{self, Source};
use crate::radios::{ComRadio, NavRadio, Radios, Which};
use crate::softkeys::Display;
use crate::unit::told;

/// The channel for an emergency, in kilohertz: 02177-03b#s4-2-quick-tuning-and-activating-121-500-mhz.
const EMERGENCY: u32 = 121_500;
/// The key for the radios to talk with has to be held for so long until it puts that channel in.
const HELD: Duration = Duration::from_secs(2);

/// The two kinds of radio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// To talk.
    Com,
    /// To navigate by.
    Nav,
}

/// What a hand does to the radios.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Hand {
    /// Turns the large ring of the knob by so many clicks, to the right positive.
    Large(Kind, i8),
    /// Turns its small ring.
    Small(Kind, i8),
    /// Pushes the knob.
    Push(Kind),
    /// Presses the transfer key.
    Press(Kind),
    /// Lets it go.
    Release(Kind),
    /// Is gone from the bezel without a word, as with a cockpit that has ended.
    Gone,
}

/// One radio.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Tuned {
    radio: Tunable,
    /// The letters of the station that it hears, and on which frequency.
    station: Option<(u32, Ident)>,
}

impl Tuned {
    /// The letters beside its active frequency. Those of the station that it goes away from are gone at once.
    fn station(&self) -> Ident {
        let active = self.radio.frequencies().map(|has| has.active);
        let its = self.station.filter(|(khz, _)| Some(*khz) == active);
        its.map(|(_, letters)| letters).unwrap_or_default()
    }
}

/// The two radios of a kind, and which of them the knob tunes.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Pair {
    first: Tuned,
    second: Tuned,
    boxed: Which,
}

impl Pair {
    const fn boxed(&mut self) -> &mut Tuned {
        match self.boxed {
            Which::First => &mut self.first,
            Which::Second => &mut self.second,
        }
    }

    fn each(&mut self) -> [&mut Tuned; 2] {
        [&mut self.first, &mut self.second]
    }
}

/// The radios as the crew tunes them.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Tuning {
    com: Pair,
    nav: Pair,
    /// Since when the transfer key to talk is held, on the left and on the right.
    held: [Option<Time>; 2],
    /// What the navigation goes by.
    source: Source,
}

impl Tuning {
    /// Goes on to what the radios say at `now`. A key is let go where a display has no `power`.
    pub(crate) fn hear(&mut self, now: Time, readings: &Readings<'_>, power: [bool; 2]) {
        for (pair, kind) in [
            (&mut self.com, UnitKind::Com),
            (&mut self.nav, UnitKind::Nav),
        ] {
            for (radio, number) in pair.each().into_iter().zip([1, 2]) {
                let says = told(readings.radios, kind, number, now);
                radio.radio.hear(&says, now);
            }
        }
        for (radio, which) in self
            .nav
            .each()
            .into_iter()
            .zip([Which::First, Which::Second])
        {
            let station = navigation_source::station(readings, which, now);
            radio.station = station.map(|(khz, letters)| (whole(khz), letters));
        }
        for (held, power) in self.held.iter_mut().zip(power) {
            if !power {
                *held = None;
            }
            let long = held.is_some_and(|at| now.since(at).is_some_and(|since| since >= HELD));
            if long {
                *held = None;
                self.com.boxed().radio.set_active(EMERGENCY, now);
            }
        }
    }

    /// Does what a hand does on the bezel of `on` at `now`, after it has heard what the radios say then.
    pub(crate) fn work(&mut self, on: Display, hand: Hand, now: Time) {
        let [left, right] = &mut self.held;
        let held = match on {
            Display::Flight => left,
            Display::MultiFunction => right,
        };
        match hand {
            Hand::Large(kind, clicks) => {
                let (pair, channels) = self.pair(kind);
                pair.boxed().radio.turn_large(channels, clicks, now);
            }
            Hand::Small(kind, clicks) => {
                let (pair, channels) = self.pair(kind);
                pair.boxed().radio.turn_small(channels, clicks, now);
            }
            Hand::Push(kind) => {
                let (pair, _) = self.pair(kind);
                pair.boxed = match pair.boxed {
                    Which::First => Which::Second,
                    Which::Second => Which::First,
                };
            }
            Hand::Press(Kind::Nav) => self.nav.boxed().radio.transfer(now),
            // It may be held for the other thing that it does, so it waits for the release.
            Hand::Press(Kind::Com) => *held = Some(now),
            Hand::Release(Kind::Com) => {
                if held.take().is_some() {
                    self.com.boxed().radio.transfer(now);
                }
            }
            Hand::Release(Kind::Nav) => {}
            Hand::Gone => *held = None,
        }
    }

    /// Hears what the navigation goes by. A radio that this goes over to gets the box.
    pub(crate) fn go_by(&mut self, source: Source) {
        if self.source == source {
            return;
        }
        self.source = source;
        if let Source::Radio(which) = source {
            self.nav.boxed = which;
        }
    }

    const fn pair(&mut self, kind: Kind) -> (&mut Pair, Channels) {
        match kind {
            Kind::Com => (&mut self.com, Channels::COM_25),
            Kind::Nav => (&mut self.nav, Channels::NAV),
        }
    }

    /// Forgets what was asked for and which key is held. What the crew has chosen stays.
    pub(crate) fn forget(&mut self) {
        self.held = [None; 2];
        for radio in self.com.each().into_iter().chain(self.nav.each()) {
            radio.radio.forget();
        }
    }

    /// What the radios are asked for in this step.
    pub(crate) fn asks(&self) -> impl Iterator<Item = Tune> + use<> {
        let radios = [
            (UnitKind::Com, 1, self.com.first),
            (UnitKind::Com, 2, self.com.second),
            (UnitKind::Nav, 1, self.nav.first),
            (UnitKind::Nav, 2, self.nav.second),
        ];
        let asks = radios.into_iter();
        asks.filter_map(|(kind, number, tuned)| tuned.radio.asks(Unit { kind, number }))
    }

    /// Writes into the bars of a display what the radios have or will have.
    pub(crate) fn show(&self, nav: &mut Radios<NavRadio>, com: &mut Radios<ComRadio>) {
        nav.first.frequencies = self.nav.first.radio.frequencies();
        nav.second.frequencies = self.nav.second.radio.frequencies();
        nav.first.station = self.nav.first.station();
        nav.second.station = self.nav.second.station();
        nav.tuned = self.nav.boxed;
        nav.selected = match self.source {
            Source::Radio(which) => Some(which),
            Source::Satellites => None,
        };
        com.first.frequencies = self.com.first.radio.frequencies();
        com.second.frequencies = self.com.second.radio.frequencies();
        com.tuned = self.com.boxed;
    }
}

/// A whole number in kilohertz, which a frequency is but for how the host has reckoned it.
pub(crate) const fn whole(frequency: Kilohertz) -> u32 {
    (frequency.0 + 0.5) as u32
}

#[cfg(test)]
mod tests;
