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

/// One thing about how a radio is listened to. Each waits for its own answer, so that a radio that does one and
/// not another shows that soon, however often the first is asked for.
#[derive(Debug, Clone, Copy, PartialEq)]
struct One<T> {
    says: Option<T>,
    /// What it was asked for and has not said yet, and when it was asked last.
    asked: Option<(T, Time)>,
    /// What it is asked for in this step.
    asks: Option<T>,
}

impl<T> Default for One<T> {
    fn default() -> Self {
        Self {
            says: None,
            asked: None,
            asks: None,
        }
    }
}

impl<T: Copy + PartialEq> One<T> {
    /// What it has or will have. None: the radio does not tell it.
    fn has(&self) -> Option<T> {
        self.says
            .map(|says| self.asked.map_or(says, |(asked, _)| asked))
    }

    fn hear(&mut self, says: Option<T>, now: Time) {
        self.says = says;
        self.asks = None;
        self.asked = self
            .asked
            .filter(|(asked, at)| lasts(*at, now, says.is_none_or(|says| says == *asked)));
    }

    fn ask(&mut self, to: T, now: Time) {
        self.asks = Some(to);
        self.asked = Some((to, now));
    }
}

/// How one radio is listened to.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Listening {
    volume: One<u8>,
    squelch_off: One<bool>,
    ident_audio: One<bool>,
    /// When the volume was last another one, or was turned.
    turned: Option<Time>,
}

impl Listening {
    /// Hears what the radio says at `now`.
    pub(super) fn hear(&mut self, radio: &Radio, now: Time) {
        let before = self.volume.has();
        self.volume.hear(percent(radio), now);
        self.squelch_off.hear(radio.squelch_off.known(), now);
        self.ident_audio.hear(radio.ident_audio.known(), now);
        if let (Some(before), Some(after)) = (before, self.volume.has())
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
        let to = self.volume.has().and_then(|volume| {
            let to = i16::from(volume).saturating_add(i16::from(clicks));
            u8::try_from(to.clamp(0, LOUDEST)).ok()
        });
        if let Some(to) = to {
            self.turned = Some(now);
            self.volume.ask(to, now);
        }
    }

    /// Pushes that knob: the squelch of a radio to talk with, the letters of one to navigate by.
    pub(super) fn push(&mut self, kind: Kind, now: Time) {
        let pushed = match kind {
            Kind::Com => &mut self.squelch_off,
            Kind::Nav => &mut self.ident_audio,
        };
        if let Some(is_on) = pushed.has() {
            pushed.ask(!is_on, now);
        }
    }

    /// What `radio`, which this is, is asked for in this step.
    pub(super) fn asks(&self, radio: Unit) -> Option<Listen> {
        let asks = Listen {
            radio,
            volume: self.volume.asks.map(|volume| Percent(f64::from(volume))),
            squelch_off: self.squelch_off.asks,
            ident_audio: self.ident_audio.asks,
        };
        let is_nothing =
            asks.volume.is_none() && asks.squelch_off.is_none() && asks.ident_audio.is_none();
        (!is_nothing).then_some(asks)
    }

    /// The volume, for as long as it is shown.
    pub(super) fn shown(&self) -> Option<u8> {
        self.volume.has().filter(|_| self.turned.is_some())
    }

    pub(super) fn is_squelch_off(&self) -> bool {
        self.squelch_off.has() == Some(true)
    }

    pub(super) fn hears_letters(&self) -> bool {
        self.ident_audio.has() == Some(true)
    }
}

/// Rounded volume in whole percent when valid and finite.
fn percent(radio: &Radio) -> Option<u8> {
    let value = radio.volume.valid()?.0;
    value
        .is_finite()
        .then(|| (value + 0.5).clamp(0.0, 100.0) as u8)
}
