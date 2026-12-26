// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The messages that the crew leaves for a later time.
//!
//! They come in the [window of the flight display](crate::alerts_window). A host that ends keeps none of
//! them.

use core::time::Duration;

use avionics_base::calendar::Date;
use avionics_base::memory::Name;

/// How many messages there are at a time.
pub const MESSAGES: usize = 4;
/// The most letters of one.
pub const LETTERS: usize = 20;
/// What a message says.
pub type Words = Name<LETTERS>;

/// The seconds of an hour and of a minute.
const HOUR_S: f64 = 3_600.0;
const MINUTE_S: f64 = 60.0;

/// When a message comes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Kind {
    /// On a day, at a time.
    Event,
    /// When its timer has run down.
    #[default]
    OneTime,
    /// Each time its timer has run down, which then begins anew.
    Periodic,
}

impl Kind {
    /// All of them, in the order of the small ring. Basis: the order in which the guide has them.
    pub(super) const ALL: [Self; 3] = [Self::Event, Self::OneTime, Self::Periodic];

    /// Its name on the page.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Event => "Event",
            Self::OneTime => "One Time",
            Self::Periodic => "Periodic",
        }
    }
}

/// A message as the page shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Scheduled {
    /// What it says. Without words it never comes.
    pub words: Words,
    /// When it comes.
    pub kind: Kind,
    /// What its timer runs down from. None until the crew has set it.
    pub timer: Option<Duration>,
    /// The day of an event.
    pub day: Option<Date>,
    /// The hour and the minute of an event, in universal time. Basis of the universal time: assumed.
    pub clock: Option<[u8; 2]>,
    /// How long it still takes. None while that is not known.
    pub remaining: Option<Duration>,
}

impl Scheduled {
    /// The instant of an event, in seconds since the beginning of 1970.
    fn at(&self) -> Option<f64> {
        let [hour, minute] = self.clock?;
        let of_day = f64::from(hour) * HOUR_S + f64::from(minute) * MINUTE_S;
        Some(self.day?.begins_s()? + of_day)
    }
}

/// A message that has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Came {
    /// Its number, from one.
    pub number: usize,
    /// What it says.
    pub words: Words,
}

/// A message, and what has become of it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Slot {
    set: Scheduled,
    /// What its timer still has to run. None when it does not run.
    left: Option<Duration>,
    /// The event has come.
    is_over: bool,
    /// The words that have come and that the crew has not deleted.
    came: Option<Words>,
    /// The crew has acknowledged them.
    is_read: bool,
}

impl Slot {
    /// Starts the timer from its beginning.
    fn start(&mut self) {
        self.left = match self.set.kind {
            Kind::Event => None,
            Kind::OneTime | Kind::Periodic => self.set.timer,
        };
    }

    /// Goes on by the time that has `passed`, to an instant that is known or not.
    fn step(&mut self, passed: Duration, unix_s: Option<f64>) {
        if self.set.words.is_empty() {
            return;
        }
        let comes = match self.set.kind {
            Kind::Event => {
                let is_there = self.set.at().zip(unix_s).is_some_and(|(at, now)| now >= at);
                let comes = is_there && !self.is_over;
                self.is_over |= is_there;
                comes
            }
            Kind::OneTime | Kind::Periodic => self.run_down(passed),
        };
        if comes {
            self.came = Some(self.set.words);
            self.is_read = false;
        }
    }

    /// Runs the timer down, and says whether it has come to its end.
    fn run_down(&mut self, passed: Duration) -> bool {
        let Some(left) = self.left else {
            return false;
        };
        if passed < left {
            self.left = Some(left.saturating_sub(passed));
            return false;
        }
        self.left = match (self.set.kind, self.set.timer) {
            (Kind::Periodic, Some(timer)) => {
                // What has passed beyond the end belongs to the next round.
                let beyond = passed.saturating_sub(left).as_nanos();
                let into = beyond.checked_rem(timer.as_nanos()).unwrap_or_default();
                let into = Duration::from_nanos(u64::try_from(into).unwrap_or_default());
                Some(timer.saturating_sub(into))
            }
            _ => None,
        };
        true
    }

    fn remaining(&self, unix_s: Option<f64>) -> Option<Duration> {
        match self.set.kind {
            Kind::Event => {
                let (at, now) = self.set.at().zip(unix_s)?;
                Duration::try_from_secs_f64((at - now).max(0.0)).ok()
            }
            // One that has run down has nothing left.
            Kind::OneTime | Kind::Periodic => self.set.timer.map(|_| self.left.unwrap_or_default()),
        }
    }
}

/// The messages.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Scheduler {
    slots: [Slot; MESSAGES],
    /// Seconds since the beginning of 1970, when the time and the day are known.
    unix_s: Option<f64>,
}

impl Scheduler {
    /// Begins to count anew: the displays have got their power back. An event that has come does not come
    /// again. Basis of that: assumed.
    pub(super) fn begin(&mut self) {
        self.slots.iter_mut().for_each(Slot::start);
    }

    /// Goes on by the time that has `passed`, to an instant that is known or not.
    pub(crate) fn step(&mut self, passed: Duration, unix_s: Option<f64>) {
        self.unix_s = unix_s;
        for slot in &mut self.slots {
            slot.step(passed, unix_s);
        }
    }

    /// The messages as the page shows them.
    #[must_use]
    pub fn shown(&self) -> [Scheduled; MESSAGES] {
        self.slots.map(|slot| Scheduled {
            remaining: slot.remaining(self.unix_s),
            ..slot.set
        })
    }

    /// Today, when it is known.
    pub(super) fn today(&self) -> Option<Date> {
        self.unix_s.map(Date::of)
    }

    /// The message of this number, from zero, as the crew has set it.
    pub(super) fn get(&self, number: usize) -> Scheduled {
        let slot = self.slots.get(number);
        slot.map(|slot| slot.set).unwrap_or_default()
    }

    /// Gives a message other words. Without words it is deleted.
    pub(crate) fn say(&mut self, number: usize, words: Words) {
        if let Some(slot) = self.slots.get_mut(number) {
            if words.is_empty() {
                let Slot { came, is_read, .. } = *slot;
                *slot = Slot {
                    came,
                    is_read,
                    ..Slot::default()
                };
                return;
            }
            let was_empty = slot.set.words.is_empty();
            slot.set.words = words;
            if was_empty {
                slot.start();
            }
        }
    }

    /// Changes when a message comes, and lets its timer run from the beginning.
    pub(crate) fn set(&mut self, number: usize, change: impl FnOnce(&mut Scheduled)) {
        if let Some(slot) = self.slots.get_mut(number) {
            change(&mut slot.set);
            slot.is_over = false;
            slot.start();
        }
    }

    /// Whether a message has come that the crew has not acknowledged.
    pub(crate) fn calls(&self) -> bool {
        let mut slots = self.slots.iter();
        slots.any(|slot| slot.came.is_some() && !slot.is_read)
    }

    /// Acknowledges everything that has come.
    pub(crate) fn acknowledge(&mut self) {
        for slot in &mut self.slots {
            slot.is_read = true;
        }
    }

    /// Deletes what has come and was acknowledged. What is scheduled stays.
    pub(crate) fn delete_read(&mut self) {
        for slot in self.slots.iter_mut().filter(|slot| slot.is_read) {
            slot.came = None;
        }
    }

    /// The messages that have come, as long as the crew has not deleted them.
    pub fn came(&self) -> impl Iterator<Item = Came> + use<> {
        let came = self.slots.map(|slot| slot.came);
        let all = came.into_iter().enumerate();
        all.filter_map(|(place, words)| {
            let number = place.saturating_add(1);
            words.map(|words| Came { number, words })
        })
    }
}

#[cfg(test)]
mod tests;
