// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! When which sound begins, and when one that goes on ends.

use std::time::{Duration, Instant};

use sim1000_avionics::chimes::{Chime, Sounds};
use sim1000_avionics::voices::Saying;

/// The chime of a warning begins so often. Basis: assumed, requirement ANN-355.
pub(super) const PERIOD: Duration = Duration::from_millis(1_500);
/// The tone of an autopilot that is disconnected begins so often, which leaves no gap. Basis: assumed, requirement
/// AFC-401.
pub(super) const WITHOUT_A_GAP: Duration = Duration::from_millis(800);

/// Something that sounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Sound {
    /// The chime of a warning, which comes again.
    Warning,
    /// The chime of a caution.
    Caution,
    /// The tone of the selected altitude.
    Altitude,
    /// The tone of an autopilot that is disconnected, which comes again.
    Disconnected,
    /// The tone at the end of the test of the servos.
    Tested,
    /// The voice.
    Voice(Saying),
}

/// What is to be done now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Due {
    /// What is over at once, though it may sound yet.
    pub(super) stops: [Option<Sound>; 2],
    /// What begins, the voice first.
    pub(super) begins: [Option<Sound>; 4],
}

/// What goes on: the chime of a warning, and the tone of the autopilot.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Ringing {
    warning: Again,
    autopilot: Again,
}

/// What one of them is: the sound that comes again, how often it begins, and what is heard where it is told once.
#[derive(Debug, Clone, Copy)]
struct Its {
    again: Sound,
    period: Duration,
    once: Sound,
}

const WARNING: Its = Its {
    again: Sound::Warning,
    period: PERIOD,
    once: Sound::Caution,
};
const AUTOPILOT: Its = Its {
    again: Sound::Disconnected,
    period: WITHOUT_A_GAP,
    once: Sound::Tested,
};

/// When a sound comes again, if it does.
#[derive(Debug, Clone, Copy, Default)]
struct Again(Option<Instant>);

impl Again {
    /// What begins `now`.
    fn go_on(&mut self, its: Its, now: Instant) -> Option<Sound> {
        let next = self.0.filter(|next| *next <= now)?;
        // After a long sleep of the computer it does not make up for what was missed.
        self.0 = next
            .checked_add(its.period)
            .filter(|next| *next > now)
            .or_else(|| now.checked_add(its.period));
        Some(its.again)
    }

    /// Hears at `now` how it is to sound, and tells what stops and what begins.
    fn hear(&mut self, its: Its, told: Option<Chime>, now: Instant) -> [Option<Sound>; 2] {
        if told == Some(Chime::Repeats) {
            let is_new = self.0.is_none().then_some(its.again);
            let begins = self.go_on(its, now).or(is_new);
            self.0 = self.0.or_else(|| now.checked_add(its.period));
            return [None, begins];
        }
        let rang = self.0.take().map(|_| its.again);
        [rang, told.map(|_| its.once)]
    }
}

impl Ringing {
    /// When something comes again, if anything does.
    pub(super) fn next(&self) -> Option<Instant> {
        let both = [self.warning.0, self.autopilot.0];
        both.into_iter().flatten().min()
    }

    /// Hears at `now` what the deck has to say.
    pub(super) fn hear(&mut self, sounds: Sounds, now: Instant) -> Due {
        let voice = sounds.says.map(Sound::Voice);
        let altitude = sounds.altitude_tone.then_some(Sound::Altitude);
        let [silent, chime] = self.warning.hear(WARNING, sounds.chime, now);
        let [still, tone] = self.autopilot.hear(AUTOPILOT, sounds.autopilot_tone, now);
        Due {
            stops: [silent, still],
            begins: [voice, altitude, chime, tone],
        }
    }

    /// Goes on to `now` without a word of the deck.
    pub(super) fn go_on(&mut self, now: Instant) -> Due {
        let warning = self.warning.go_on(WARNING, now);
        let tone = self.autopilot.go_on(AUTOPILOT, now);
        Due {
            begins: [warning, tone, None, None],
            ..Due::default()
        }
    }
}

#[cfg(test)]
mod tests;
