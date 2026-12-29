// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The knobs and the transfer keys of the radios.
//!
//! The deck asks a radio for a frequency, and the radio says later what it has. Until then the deck shows
//! what it has asked for and goes on from there, or fast clicks would all begin at the same old frequency.
//!
//! Both displays tune the same radios. With a display that does not work the radios of its number are lost.
//!
//! Not here yet: the channels of 8.33 kHz between those of 25.

mod listening;

use core::time::Duration;

use avionics_base::memory::Ident;
use avionics_base::readings::{Kilohertz, Radio, Readings, Unit, UnitKind};
use avionics_base::time::Time;
use avionics_base::tuning::{Channels, Tune};

pub use listening::Listen;

use self::listening::Listening;
use crate::load_frequency::{LoadWindow, Place};
use crate::navigation_source::{self, Source};
use crate::radios::{ComRadio, ComSign, Frequencies, NavRadio, Radios, Which};
use crate::reach;
use crate::softkeys::Display;

/// The channel for an emergency, in kilohertz: 02177-03b#s4-2-quick-tuning-and-activating-121-500-mhz.
const EMERGENCY: u32 = 121_500;
/// The key for the radios to talk with has to be held for so long until it puts that channel in.
const HELD: Duration = Duration::from_secs(2);
/// A radio that does not have after this long what it was asked for will not get it. Basis: assumed.
pub(crate) const PATIENCE: Duration = Duration::from_secs(1);
/// What a radio says so soon after it was asked may still be from before. Basis: assumed.
pub(crate) const ON_ITS_WAY: Duration = Duration::from_millis(200);

/// The two kinds of radio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// To talk.
    Com,
    /// To navigate by.
    Nav,
}

impl Kind {
    /// Which kind can be tuned to so many kilohertz. Basis of the limits: CNS-058 and the channels of a VOR.
    pub(crate) const fn of(khz: u32) -> Option<Self> {
        match khz {
            108_000..=117_950 => Some(Self::Nav),
            118_000..=136_990 => Some(Self::Com),
            _ => None,
        }
    }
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
    /// Turns the knob for the volume by so many clicks, to the right positive.
    Volume(Kind, i8),
    /// Pushes that knob.
    PushVolume(Kind),
    /// Presses the transfer key.
    Press(Kind),
    /// Lets it go.
    Release(Kind),
    /// Is gone from the bezel without a word, as with a cockpit that has ended.
    Gone,
}

/// A frequency for each field of a radio, where there is one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Fields {
    active: Option<u32>,
    standby: Option<u32>,
}

/// One radio.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Tuned {
    /// What the radio says that it has.
    says: Fields,
    /// What it was asked for and has not said yet, and when it was asked last.
    asked: Option<(Fields, Time)>,
    /// What it is asked for in this step.
    asks: Fields,
    /// The letters of the station that it hears, and on which frequency.
    station: Option<(u32, Ident)>,
    /// Whether one to talk with sends or hears something.
    sign: Option<ComSign>,
    /// How the crew listens to it.
    listening: Listening,
}

impl Tuned {
    /// What it has or will have. None when neither frequency is known (or the radio cannot be reached).
    fn frequencies(&self) -> Option<Frequencies> {
        if self.says == Fields::default() {
            return None;
        }
        let (asked, _) = self.asked.unwrap_or_default();
        Some(Frequencies {
            active: asked.active.or(self.says.active),
            standby: asked.standby.or(self.says.standby),
        })
    }

    /// The letters beside its active frequency. Those of the station that it goes away from are gone at once.
    fn station(&self) -> Ident {
        let active = self
            .frequencies()
            .and_then(|frequencies| frequencies.active);
        let its = self.station.filter(|(khz, _)| Some(*khz) == active);
        its.map(|(_, letters)| letters).unwrap_or_default()
    }

    /// Hears what the radio says at `now`. One that does not know either field gets nothing either.
    fn hear(&mut self, radio: &Radio, now: Time) {
        let says = tuned(radio);
        self.says = says;
        self.asks = Fields::default();
        self.asked = self.asked.filter(|(asked, at)| {
            says != Fields::default() && {
                let is_there = asked
                    .active
                    .is_none_or(|active| Some(active) == says.active)
                    && asked
                        .standby
                        .is_none_or(|standby| Some(standby) == says.standby);
                lasts(*at, now, is_there)
            }
        });
        self.listening.hear(radio, now);
        self.sign = com_sign(radio);
    }

    /// What the box shows in the place of the arrow when it is one to talk with. Precedence: TX, RX, SQ (CNS-198).
    fn sign(&self) -> Option<ComSign> {
        let squelch = self.listening.is_squelch_off();
        self.sign.or(squelch.then_some(ComSign::SquelchOff))
    }

    /// Asks it at `now` for what `change` makes of what it has. Nobody knows that of one that has said
    /// nothing, and so it is not asked.
    fn ask(&mut self, now: Time, change: impl FnOnce(Frequencies) -> Fields) {
        let Some(has) = self.frequencies() else {
            return;
        };
        let new = change(has);
        if new == Fields::default() {
            return;
        }
        let over = |old: Fields| Fields {
            active: new.active.or(old.active),
            standby: new.standby.or(old.standby),
        };
        self.asks = over(self.asks);
        self.asked = Some((over(self.asked.unwrap_or_default().0), now));
    }

    fn transfer(&mut self, now: Time) {
        self.ask(now, |has| match (has.active, has.standby) {
            (Some(active), Some(standby)) => Fields {
                active: Some(standby),
                standby: Some(active),
            },
            _ => Fields::default(),
        });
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
    const fn radio(&mut self, which: Which) -> &mut Tuned {
        match which {
            Which::First => &mut self.first,
            Which::Second => &mut self.second,
        }
    }

    const fn boxed(&mut self) -> &mut Tuned {
        self.radio(self.boxed)
    }

    fn turn(&mut self, now: Time, to: impl FnOnce(u32) -> u32) {
        self.boxed().ask(now, |has| Fields {
            active: None,
            standby: has.standby.map(to),
        });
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
    /// Which COM radio is selected on the audio panel for transmitting.
    com_selected: Option<Which>,
}

impl Tuning {
    /// Goes on to what the radios say at `now`. A key is let go on a display that does not work.
    pub(crate) fn hear(&mut self, now: Time, readings: &Readings<'_>, works: [bool; 2]) {
        for (pair, kind) in [
            (&mut self.com, UnitKind::Com),
            (&mut self.nav, UnitKind::Nav),
        ] {
            for (radio, number) in pair.each().into_iter().zip([1, 2]) {
                radio.hear(&reach::radio(readings, kind, number, now), now);
            }
        }
        let [first_sel, second_sel] = [1, 2].map(|number| {
            let radio = reach::radio(readings, UnitKind::Com, number, now);
            radio.selected_to_transmit.known()
        });
        self.com_selected = match (first_sel, second_sel) {
            (Some(true), Some(true)) => None,
            (Some(true), _) => Some(Which::First),
            (_, Some(true)) => Some(Which::Second),
            _ => None,
        };
        for (radio, which) in self
            .nav
            .each()
            .into_iter()
            .zip([Which::First, Which::Second])
        {
            let station = navigation_source::station(readings, which, now);
            radio.station = station.map(|(khz, letters)| (whole(khz), letters));
        }
        for (held, works) in self.held.iter_mut().zip(works) {
            if !works {
                *held = None;
            }
        }
    }

    /// Checks held transfer keys after all hands of this step have been processed.
    pub(crate) fn finish(&mut self, now: Time, works: [bool; 2]) {
        for (held, works) in self.held.iter_mut().zip(works) {
            if !works {
                *held = None;
            }
            let long = held.is_some_and(|at| now.since(at).is_some_and(|since| since >= HELD));
            if long {
                *held = None;
                self.com.boxed().ask(now, |_| Fields {
                    active: Some(EMERGENCY),
                    standby: None,
                });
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
                pair.turn(now, |khz| channels.coarse(khz, clicks));
            }
            Hand::Small(kind, clicks) => {
                let (pair, channels) = self.pair(kind);
                pair.turn(now, |khz| channels.fine(khz, clicks));
            }
            Hand::Push(kind) => {
                let (pair, _) = self.pair(kind);
                pair.boxed = match pair.boxed {
                    Which::First => Which::Second,
                    Which::Second => Which::First,
                };
            }
            Hand::Volume(kind, clicks) => {
                let (pair, _) = self.pair(kind);
                pair.boxed().listening.turn(clicks, now);
            }
            Hand::PushVolume(kind) => {
                let (pair, _) = self.pair(kind);
                pair.boxed().listening.push(kind, now);
            }
            Hand::Press(Kind::Nav) => self.nav.boxed().transfer(now),
            // It may be held for the other thing that it does, so it waits for the release.
            Hand::Press(Kind::Com) => *held = Some(now),
            Hand::Release(Kind::Com) => {
                if held.take().is_some() {
                    self.com.boxed().transfer(now);
                }
            }
            Hand::Release(Kind::Nav) => {}
            Hand::Gone => *held = None,
        }
    }

    /// Puts a frequency into a field. The one that was active goes into the standby field, as with the frequency of
    /// an approach: CNS-088. Basis for any other frequency: assumed. One that is active already leaves the standby
    /// field as it is.
    pub(crate) fn load(&mut self, window: LoadWindow, place: Place, now: Time) {
        let khz = Some(window.khz);
        let (pair, _) = self.pair(window.kind);
        pair.radio(place.radio).ask(now, |has| {
            if place.is_active && has.active == khz {
                Fields::default()
            } else if place.is_active {
                Fields {
                    active: khz,
                    standby: has.active,
                }
            } else {
                Fields {
                    active: None,
                    standby: khz,
                }
            }
        });
    }

    /// Puts a frequency into the standby field of the radio that has the tuning box, as the guide has it for the
    /// window with the nearest airports: 02177-03b#s4-2-auto-tuning-a-com-frequency-for-a-nearby-airport-from-the.
    /// That it is that radio is assumed. Nothing comes of one to which no radio can be tuned.
    pub(crate) fn load_standby(&mut self, khz: u32, now: Time) {
        if let Some(kind) = Kind::of(khz) {
            let (pair, _) = self.pair(kind);
            pair.boxed().ask(now, |_| Fields {
                active: None,
                standby: Some(khz),
            });
        }
    }

    /// The frequency that this radio to navigate by was asked to go to, until it says that it has it.
    pub(crate) fn goes_to(&self, which: Which) -> Option<u32> {
        let radio = match which {
            Which::First => &self.nav.first,
            Which::Second => &self.nav.second,
        };
        let shown = radio.frequencies()?.active?;
        (Some(shown) != radio.says.active).then_some(shown)
    }

    /// The frequency on which the crew talks. None while nobody knows which radio transmits.
    pub(crate) fn talks_on(&self) -> Option<u32> {
        let radio = match self.com_selected? {
            Which::First => &self.com.first,
            Which::Second => &self.com.second,
        };
        radio.frequencies()?.active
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
        self.com_selected = None;
        for radio in self.com.each().into_iter().chain(self.nav.each()) {
            radio.asked = None;
            radio.asks = Fields::default();
            radio.sign = None;
            radio.listening = Listening::default();
        }
    }

    /// What the radios are asked for in this step.
    pub(crate) fn asks(&self) -> impl Iterator<Item = Tune> + use<> {
        let khz = |khz: u32| Kilohertz(f64::from(khz));
        let asks = self.radios().into_iter().map(move |(unit, radio)| Tune {
            radio: unit,
            active: radio.asks.active.map(khz),
            standby: radio.asks.standby.map(khz),
        });
        asks.filter(|tune| tune.active.is_some() || tune.standby.is_some())
    }

    /// The same of how they are listened to.
    pub(crate) fn listens(&self) -> impl Iterator<Item = Listen> + use<> {
        let radios = self.radios().into_iter();
        radios.filter_map(|(unit, radio)| radio.listening.asks(unit))
    }

    fn radios(&self) -> [(Unit, Tuned); 4] {
        [
            (UnitKind::Com, 1, self.com.first),
            (UnitKind::Com, 2, self.com.second),
            (UnitKind::Nav, 1, self.nav.first),
            (UnitKind::Nav, 2, self.nav.second),
        ]
        .map(|(kind, number, radio)| (Unit { kind, number }, radio))
    }

    /// Writes into the bars of a display what the radios have or will have.
    pub(crate) fn show(&self, nav: &mut Radios<NavRadio>, com: &mut Radios<ComRadio>) {
        nav.first.frequencies = self.nav.first.frequencies();
        nav.second.frequencies = self.nav.second.frequencies();
        nav.first.station = self.nav.first.station();
        nav.second.station = self.nav.second.station();
        nav.first.heard = self.nav.first.listening.hears_letters();
        nav.second.heard = self.nav.second.listening.hears_letters();
        nav.tuned = self.nav.boxed;
        nav.volume = shown_volume(&self.nav);
        nav.selected = match self.source {
            Source::Radio(which) => Some(which),
            Source::Satellites => None,
        };
        com.first.frequencies = self.com.first.frequencies();
        com.second.frequencies = self.com.second.frequencies();
        com.first.sign = self.com.first.sign();
        com.second.sign = self.com.second.sign();
        com.tuned = self.com.boxed;
        com.selected = self.com_selected;
        com.volume = shown_volume(&self.com);
    }
}

fn shown_volume(pair: &Pair) -> Option<u8> {
    let radio = match pair.boxed {
        Which::First => &pair.first,
        Which::Second => &pair.second,
    };
    radio.listening.shown()
}

/// Whether what was asked for `at` a time still counts at `now`, when the radio says that it is there or not.
fn lasts(at: Time, now: Time, is_there: bool) -> bool {
    let since = now.since(at).unwrap_or(PATIENCE);
    since < if is_there { ON_ITS_WAY } else { PATIENCE }
}

fn com_sign(radio: &Radio) -> Option<ComSign> {
    if radio.transmitting.known() == Some(true) {
        Some(ComSign::Transmitting)
    } else if radio.receiving.known() == Some(true) {
        Some(ComSign::Receiving)
    } else {
        None
    }
}

/// What a radio is tuned to in each field, independently.
fn tuned(radio: &Radio) -> Fields {
    Fields {
        active: radio.active.valid().map(whole),
        standby: radio.standby.valid().map(whole),
    }
}

/// A whole number in kilohertz, which a frequency is but for how the host has reckoned it.
pub(crate) const fn whole(frequency: Kilohertz) -> u32 {
    (frequency.0 + 0.5) as u32
}

#[cfg(test)]
mod tests;
