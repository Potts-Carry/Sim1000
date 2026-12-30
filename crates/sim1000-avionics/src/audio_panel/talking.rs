// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The radios to talk with: on which of them the crew talks, which it hears, and who holds a key for talking, and for
//! how long.

use core::time::Duration;

use avionics_base::time::Time;

use super::{AudioPanel, Seat, is_on, one_of};
use crate::radios::Which;

/// A radio stops transmitting when the key for talking has been held for so long, which is stuck then: CNS-190.
const TRANSMITS: Duration = Duration::from_secs(35);

fn is_too_long(since: Time, now: Time) -> bool {
    now.since(since).is_some_and(|held| held >= TRANSMITS)
}

/// What a radio says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Said {
    /// The simulator has a panel of its own, on which this radio is selected for transmitting or is not.
    pub(super) is_selected: Option<bool>,
    pub(super) transmits: bool,
    pub(super) receives: bool,
}

/// The radios to talk with. The first is selected with its receiver at first. Basis: assumed, requirement CNS-211.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Talking {
    /// The radios with the microphones.
    microphones: [bool; 2],
    /// Those that are heard.
    receivers: [bool; 2],
    /// Those that are heard only because they got the microphones.
    came_along: [bool; 2],
    /// The keys for the microphones that a hand holds.
    held: [bool; 2],
    /// Since when the key for talking is held, of the pilot and of the copilot.
    talks: [Option<Time>; 2],
    /// What the simulator said last of its own panel.
    said: [Option<bool>; 2],
    transmits: [bool; 2],
    /// Since when each says that it transmits while nobody tells of a key that is held on it.
    alone: [Option<Time>; 2],
    receives: [bool; 2],
}

impl Default for Talking {
    fn default() -> Self {
        Self {
            microphones: [true, false],
            receivers: [true, false],
            came_along: [true, false],
            held: [false; 2],
            talks: [None; 2],
            said: [None; 2],
            transmits: [false; 2],
            alone: [None; 2],
            receives: [false; 2],
        }
    }
}

impl Talking {
    /// Hears what the radios say. What the simulator says anew of its own panel counts like a key of this one; what
    /// it only repeats does not take back what the crew has chosen here. While the panel does not work nothing is
    /// chosen.
    pub(super) fn hear(&mut self, radios: [Said; 2], works: bool) {
        self.transmits = radios.map(|radio| radio.transmits);
        self.receives = radios.map(|radio| radio.receives);
        if !works {
            return;
        }
        let said = radios.map(|radio| radio.is_selected);
        let mut before = self.said.into_iter().zip(said);
        let is_new = before.any(|(before, now)| now.is_some() && now != before);
        let [first, second] = &mut self.said;
        let [is_first, is_second] = said;
        *first = is_first.or(*first);
        *second = is_second.or(*second);
        if is_new {
            // One of which nothing is said keeps the microphones only if the other one did not get them.
            let has_one = said.contains(&Some(true));
            let [old_first, old_second] = self.microphones.map(|is_on| is_on && !has_one);
            self.select([
                is_first.unwrap_or(old_first),
                is_second.unwrap_or(old_second),
            ]);
        }
    }

    /// Gives the microphones to these radios. Each brings its receiver along, and takes it away with it unless the
    /// crew has chosen that by its own key.
    fn select(&mut self, microphones: [bool; 2]) {
        self.microphones = microphones;
        for which in [Which::First, Which::Second] {
            let came_along = one_of(&mut self.came_along, which);
            let is_heard = one_of(&mut self.receivers, which);
            match (is_on(microphones, which), *is_heard) {
                (true, false) => (*is_heard, *came_along) = (true, true),
                (false, true) if *came_along => (*is_heard, *came_along) = (false, false),
                _ => {}
            }
        }
    }

    /// Presses the key for the microphones to this radio. While that to the other one is held each pilot gets a radio.
    pub(super) fn press(&mut self, which: Which) {
        *one_of(&mut self.held, which) = true;
        let is_both = self.held == [true, true];
        self.select([
            is_both || which == Which::First,
            is_both || which == Which::Second,
        ]);
    }

    pub(super) const fn release(&mut self, which: Which) {
        *one_of(&mut self.held, which) = false;
    }

    /// Presses the key for the receiver of this radio.
    pub(super) const fn turn_receiver(&mut self, which: Which) {
        let is_heard = one_of(&mut self.receivers, which);
        *is_heard = !*is_heard;
        *one_of(&mut self.came_along, which) = false;
    }

    /// Holds the key for talking at this seat. One that is held already goes on.
    pub(super) fn talk(&mut self, seat: Seat, now: Time) {
        let [pilot, copilot] = &mut self.talks;
        let since = match seat {
            Seat::Pilot => pilot,
            Seat::Copilot => copilot,
        };
        *since = since.or(Some(now));
    }

    pub(super) const fn hush(&mut self, seat: Seat) {
        let [pilot, copilot] = &mut self.talks;
        match seat {
            Seat::Pilot => *pilot = None,
            Seat::Copilot => *copilot = None,
        }
    }

    pub(super) const fn let_go(&mut self) {
        self.held = [false; 2];
        self.talks = [None; 2];
    }

    pub(super) const fn forget(&mut self) {
        self.said = [None; 2];
        self.alone = [None; 2];
    }

    /// The keys of the panel are dead, and those on the yokes are not.
    pub(super) const fn lose_power(&mut self) {
        self.held = [false; 2];
    }

    pub(super) const fn microphones(&self) -> [bool; 2] {
        self.microphones
    }

    pub(super) const fn hears(&self, which: Which) -> bool {
        is_on(self.receivers, which)
    }

    /// Whether both receivers are on.
    pub(super) const fn hears_both(&self) -> bool {
        matches!(self.receivers, [true, true])
    }

    const fn since(&self, seat: Seat) -> Option<Time> {
        let [pilot, copilot] = self.talks;
        match seat {
            Seat::Pilot => pilot,
            Seat::Copilot => copilot,
        }
    }

    pub(super) const fn is_held(&self, seat: Seat) -> bool {
        self.since(seat).is_some()
    }

    /// Whether the key at this seat is held and has not been for too long.
    pub(super) fn is_talking(&self, seat: Seat, now: Time) -> bool {
        let held = self.since(seat).and_then(|at| now.since(at));
        held.is_some_and(|held| held < TRANSMITS)
    }

    /// Whether the key at this seat has been held for too long.
    fn is_stuck(&self, seat: Seat, now: Time) -> bool {
        self.since(seat).is_some_and(|at| is_too_long(at, now))
    }

    /// Whether this radio says that it transmits.
    pub(super) const fn says_it_transmits(&self, which: Which) -> bool {
        is_on(self.transmits, which)
    }

    /// Whether a radio says that it transmits.
    pub(super) const fn is_transmitting(&self) -> bool {
        matches!(self.transmits, [true, _] | [_, true])
    }

    /// Whether a radio receives that the crew hears.
    pub(super) const fn is_receiving(&self) -> bool {
        let ([first, second], [hears_first, hears_second]) = (self.receives, self.receivers);
        (first && hears_first) || (second && hears_second)
    }

    /// Whether a radio receives on which the crew talks. It is that one which is recorded.
    pub(super) const fn is_recorded(&self) -> bool {
        let ([first, second], [on_first, on_second]) = (self.receives, self.microphones);
        (first && on_first) || (second && on_second)
    }
}

impl AudioPanel {
    /// Counts for how long each radio transmits of which nobody tells who holds the key. While a key is told, that alone
    /// counts: a radio that two pilots use one after the other says without a break that it transmits.
    pub(super) fn count_radios(&mut self) {
        for which in [Which::First, Which::Second] {
            let is_alone = self.talking.says_it_transmits(which) && !self.is_held_to_talk(which);
            let since = one_of(&mut self.talking.alone, which);
            *since = is_alone.then(|| since.unwrap_or(self.now));
        }
    }

    /// Whether the key for talking on this radio is stuck: it has been held for so long that the radio has stopped, on
    /// whatever radio that began.
    #[must_use]
    pub fn is_stuck(&self, which: Which) -> bool {
        let [first, second] = self.talking.alone;
        let alone = match which {
            Which::First => first,
            Which::Second => second,
        };
        let mut seats = [Seat::Pilot, Seat::Copilot].into_iter();
        alone.is_some_and(|at| is_too_long(at, self.now))
            || seats.any(|seat| {
                self.talking.is_stuck(seat, self.now) && is_on(self.talks_from(seat), which)
            })
    }
}
