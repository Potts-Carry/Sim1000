// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! How the crew listens to a radio: its volume, its squelch, and the letters of a station as they sound.
//!
//! As with a frequency the deck asks the radio, shows what it has asked for, and goes back to what the radio says when
//! nothing comes of it. What a radio does not tell of itself nobody can turn from where it is, so it is not asked.

use core::time::Duration;

use avionics_base::readings::{Percent, Radio, Unit};
use avionics_base::time::Time;

use super::{Kind, lasts};

/// How long a changed volume replaces the standby frequency: CNS-059, CNS-078.
const SHOWN: Duration = Duration::from_secs(2);
const LOUDEST: i16 = 100;

/// What a deck asks of how a radio is listened to. It says what is to be and never by how much that is to change, so
/// asking twice does what asking once does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Listen {
    /// The radio, of the kind `Com` or `Nav`.
    pub radio: Unit,
    /// How loud it is to be; none leaves it as it is.
    pub volume: Option<Percent>,
    /// Whether the automatic squelch is to be off, so that the noise is heard; none leaves it as it is.
    pub squelch_off: Option<bool>,
    /// Whether the letters of the station are to be heard; none leaves it as it is.
    pub ident_audio: Option<bool>,
}

/// What of it is told or asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Set {
    volume: Option<u8>,
    squelch_off: Option<bool>,
    ident_audio: Option<bool>,
}

impl Set {
    /// This, and what `old` has where this has nothing.
    fn over(self, old: Self) -> Self {
        Self {
            volume: self.volume.or(old.volume),
            squelch_off: self.squelch_off.or(old.squelch_off),
            ident_audio: self.ident_audio.or(old.ident_audio),
        }
    }

    /// Of what the radio `says` that it has, what it has or will have when this was asked of it.
    fn of(self, says: Self) -> Self {
        Self {
            volume: says.volume.map(|says| self.volume.unwrap_or(says)),
            squelch_off: says
                .squelch_off
                .map(|says| self.squelch_off.unwrap_or(says)),
            ident_audio: says
                .ident_audio
                .map(|says| self.ident_audio.unwrap_or(says)),
        }
    }
}

/// How one radio is listened to.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Listening {
    says: Set,
    /// What it was asked for and has not said yet, and when it was asked last.
    asked: Option<(Set, Time)>,
    /// What it is asked for in this step.
    asks: Set,
    /// When the volume was last another one, or was turned.
    turned: Option<Time>,
}

impl Listening {
    /// What it has or will have.
    fn has(&self) -> Set {
        self.asked.unwrap_or_default().0.of(self.says)
    }

    /// Hears what the radio says at `now`.
    pub(super) fn hear(&mut self, radio: &Radio, now: Time) {
        let before = self.has().volume;
        let says = Set {
            volume: percent(radio),
            squelch_off: radio.squelch_off.known(),
            ident_audio: radio.ident_audio.known(),
        };
        self.says = says;
        self.asks = Set::default();
        self.asked = self
            .asked
            .filter(|(asked, at)| lasts(*at, now, asked.of(says) == says));
        if let (Some(before), Some(after)) = (before, self.has().volume)
            && before != after
        {
            self.turned = Some(now);
        }
        self.turned = self
            .turned
            .filter(|at| now.since(*at).is_some_and(|since| since < SHOWN));
    }

    /// Turns the knob of the volume by so many clicks at `now`, a percent each. Basis of the step: assumed, CNS-203.
    pub(super) fn turn(&mut self, clicks: i8, now: Time) {
        let Some(volume) = self.has().volume else {
            return;
        };
        let to = i16::from(volume)
            .saturating_add(i16::from(clicks))
            .clamp(0, LOUDEST);
        self.turned = Some(now);
        self.ask(
            Set {
                volume: u8::try_from(to).ok(),
                ..Set::default()
            },
            now,
        );
    }

    /// Pushes that knob: the squelch of a radio to talk with, the letters of one to navigate by.
    pub(super) fn push(&mut self, kind: Kind, now: Time) {
        let has = self.has();
        let set = match kind {
            Kind::Com => Set {
                squelch_off: has.squelch_off.map(|is_off| !is_off),
                ..Set::default()
            },
            Kind::Nav => Set {
                ident_audio: has.ident_audio.map(|is_heard| !is_heard),
                ..Set::default()
            },
        };
        if set != Set::default() {
            self.ask(set, now);
        }
    }

    fn ask(&mut self, set: Set, now: Time) {
        self.asks = set.over(self.asks);
        self.asked = Some((set.over(self.asked.unwrap_or_default().0), now));
    }

    /// What `radio`, which this is, is asked for in this step.
    pub(super) fn asks(&self, radio: Unit) -> Option<Listen> {
        let asks = self.asks;
        (asks != Set::default()).then(|| Listen {
            radio,
            volume: asks.volume.map(|volume| Percent(f64::from(volume))),
            squelch_off: asks.squelch_off,
            ident_audio: asks.ident_audio,
        })
    }

    /// The volume, for as long as it is shown.
    pub(super) fn shown(&self) -> Option<u8> {
        self.has().volume.filter(|_| self.turned.is_some())
    }

    pub(super) fn is_squelch_off(&self) -> bool {
        self.has().squelch_off == Some(true)
    }

    pub(super) fn hears_letters(&self) -> bool {
        self.has().ident_audio == Some(true)
    }
}

/// Rounded volume in whole percent when valid and finite.
fn percent(radio: &Radio) -> Option<u8> {
    let value = radio.volume.valid()?.0;
    value
        .is_finite()
        .then(|| (value + 0.5).clamp(0.0, 100.0) as u8)
}
