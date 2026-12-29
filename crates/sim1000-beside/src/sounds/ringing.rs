// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! When which sound begins, and when the chime of a warning ends.

use std::time::{Duration, Instant};

use sim1000_avionics::chimes::{Chime, Sounds};
use sim1000_avionics::voices::Saying;

/// The chime of a warning begins so often. Basis: assumed, requirement ANN-355.
pub(super) const PERIOD: Duration = Duration::from_millis(1_500);

/// Something that sounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Sound {
    /// The chime of a warning, which comes again.
    Warning,
    /// The chime of a caution.
    Caution,
    /// The tone of the selected altitude.
    Altitude,
    /// The voice.
    Voice(Saying),
}

/// What is to be done now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Due {
    /// The chime of the warning is over at once, though it may sound yet.
    pub(super) stops: bool,
    /// What begins, the voice first.
    pub(super) begins: [Option<Sound>; 3],
}

/// The chime that comes again.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Ringing {
    next: Option<Instant>,
}

impl Ringing {
    /// When the chime comes again, if it does.
    pub(super) const fn next(&self) -> Option<Instant> {
        self.next
    }

    /// Hears at `now` what the deck has to say.
    pub(super) fn hear(&mut self, sounds: Sounds, now: Instant) -> Due {
        let voice = sounds.says.map(Sound::Voice);
        let altitude = sounds.altitude_tone.then_some(Sound::Altitude);
        let [stops, chime] = match sounds.chime {
            Some(Chime::Repeats) => {
                let is_due = self.go_on(now).begins.contains(&Some(Sound::Warning));
                let begins = is_due || self.next.is_none();
                self.next = self.next.or_else(|| now.checked_add(PERIOD));
                [None, begins.then_some(Sound::Warning)]
            }
            once => {
                let rang = self.next.take().map(|_| Sound::Warning);
                [rang, once.map(|_| Sound::Caution)]
            }
        };
        Due {
            stops: stops.is_some(),
            begins: [voice, altitude, chime],
        }
    }

    /// Goes on to `now` without a word of the deck.
    pub(super) fn go_on(&mut self, now: Instant) -> Due {
        let Some(next) = self.next.filter(|next| *next <= now) else {
            return Due::default();
        };
        // After a long sleep of the computer it does not make up for what was missed.
        self.next = next
            .checked_add(PERIOD)
            .filter(|next| *next > now)
            .or_else(|| now.checked_add(PERIOD));
        Due {
            stops: false,
            begins: [Some(Sound::Warning), None, None],
        }
    }
}

#[cfg(test)]
mod tests;
