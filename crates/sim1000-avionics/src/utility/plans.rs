// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew enters for the messages of a later time.

use core::time::Duration;

use avionics_base::calendar::Date;

use super::fields::{Entry, parted, together, turned};
use super::scheduler::{Kind, LETTERS, Scheduled, Scheduler, Words};

/// A part of a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Part {
    /// What it says.
    #[default]
    Words,
    /// When it comes.
    Kind,
    /// What its timer runs down from, or the day of an event.
    Time,
    /// The time of an event. No other message has this part.
    Clock,
}

/// The letters of a message that is being entered, blanks among them.
pub type Letters = [u8; LETTERS];

/// What can stand at a place of a message, in the order of the small ring. Basis: assumed; the guide
/// has a message of capital letters and names no others.
const ALPHABET: &[u8] = b" ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
/// How far each figure of a timer goes, and the seconds that a one stands for there.
const HIGHEST: [u8; 7] = [9, 9, 9, 5, 9, 5, 9];
const WORTH: [u32; 7] = [360_000, 36_000, 3_600, 600, 60, 10, 1];
/// The day at which an entry begins while nobody knows which day it is. Basis: assumed.
pub(crate) const SOME_DAY: Date = Date {
    year: 2_000,
    month: 1,
    day: 1,
};
const MONTHS: i32 = 12;
const DAYS: i32 = 31;

/// The figures of a time, with no more than 999 hours.
#[must_use]
pub fn long_figures(time: Duration) -> [u8; 7] {
    parted(time, WORTH, HIGHEST)
}

/// A number so many clicks further, round from the last to the first.
fn round(is: i32, [first, many]: [i32; 2], clicks: i8) -> i32 {
    let from = is.saturating_sub(first).saturating_add(i32::from(clicks));
    let into = from.checked_rem_euclid(many).unwrap_or_default();
    into.saturating_add(first)
}

fn small(number: i32) -> u8 {
    u8::try_from(number).unwrap_or_default()
}

/// The letters of `words`, filled up with blanks.
fn letters(words: &str) -> Letters {
    let mut letters = [b' '; LETTERS];
    for (letter, from) in letters.iter_mut().zip(words.bytes()) {
        *letter = from;
    }
    letters
}

/// The words that these letters are, without the blanks around them.
fn words(letters: &Letters) -> Words {
    let text = core::str::from_utf8(letters).unwrap_or_default();
    Words::new(text.trim()).unwrap_or_default()
}

/// Turns the small ring on a part of message `number`.
pub(super) fn choose(
    scheduler: &Scheduler,
    (number, part): (usize, Part),
    entry: Option<Entry>,
    clicks: i8,
) -> Entry {
    let set = scheduler.get(number);
    match (part, set.kind) {
        (Part::Words, _) => {
            let (mut letters, place) = match entry {
                Some(Entry::Words(letters, place)) => (letters, place),
                _ => (letters(&set.words), 0),
            };
            if let Some(letter) = letters.get_mut(place) {
                *letter = other_letter(*letter, clicks);
            }
            Entry::Words(letters, place)
        }
        (Part::Kind, _) => {
            let is = match entry {
                Some(Entry::Kind(kind)) => kind,
                _ => set.kind,
            };
            Entry::Kind(other_kind(is, clicks))
        }
        (Part::Time, Kind::Event) => {
            let (day, place) = match entry {
                Some(Entry::Day(day, place)) => (day, place),
                _ => (set.day.or(scheduler.today()).unwrap_or(SOME_DAY), 0),
            };
            Entry::Day(other_day(day, place, clicks), place)
        }
        (Part::Time, _) => {
            let (mut figures, place) = match entry {
                Some(Entry::Timer(figures, place)) => (figures, place),
                _ => (long_figures(set.timer.unwrap_or_default()), 0),
            };
            if let Some((figure, highest)) = figures.iter_mut().zip(HIGHEST).nth(place) {
                *figure = turned(*figure, highest, clicks);
            }
            Entry::Timer(figures, place)
        }
        (Part::Clock, _) => {
            let (mut clock, place) = match entry {
                Some(Entry::Clock(clock, place)) => (clock, place),
                _ => (set.clock.unwrap_or_default(), 0),
            };
            if let Some((number, highest)) = clock.iter_mut().zip([23, 59]).nth(place) {
                *number = turned(*number, highest, clicks);
            }
            Entry::Clock(clock, place)
        }
    }
}

fn other_letter(letter: u8, clicks: i8) -> u8 {
    let place = ALPHABET.iter().position(|one| *one == letter);
    let many = i32::try_from(ALPHABET.len()).unwrap_or_default();
    let place = i32::try_from(place.unwrap_or_default()).unwrap_or_default();
    let to = usize::from(small(round(place, [0, many], clicks)));
    ALPHABET.get(to).copied().unwrap_or(b' ')
}

/// The kind so many clicks further, with no way beyond the first and the last.
fn other_kind(is: Kind, clicks: i8) -> Kind {
    let place = Kind::ALL.iter().position(|kind| *kind == is);
    let to = place
        .unwrap_or_default()
        .saturating_add_signed(isize::from(clicks));
    let last = Kind::ALL.len().saturating_sub(1);
    Kind::ALL.get(to.min(last)).copied().unwrap_or(is)
}

/// This day with its number, its month or its year so many clicks further, whichever has the cursor.
pub(crate) fn other_day(day: Date, place: usize, clicks: i8) -> Date {
    match place {
        0 => Date {
            day: small(round(i32::from(day.day), [1, DAYS], clicks)),
            ..day
        },
        1 => Date {
            month: small(round(i32::from(day.month), [1, MONTHS], clicks)),
            ..day
        },
        // Its two figures say no century, and it stays in this one.
        _ => Date {
            year: round(day.year, [2_000, 100], clicks),
            ..day
        },
    }
}

/// Confirms what was entered. False: it is no day of the calendar, and stands there as it was.
pub(super) fn confirm(scheduler: &mut Scheduler, number: usize, entry: Entry) -> bool {
    let mut set = |change: &dyn Fn(&mut Scheduled)| scheduler.set(number, change);
    match entry {
        Entry::Words(letters, _) => scheduler.say(number, words(&letters)),
        Entry::Kind(kind) => set(&|set| set.kind = kind),
        Entry::Timer(figures, _) => {
            let timer = Some(together(figures, WORTH)).filter(|timer| !timer.is_zero());
            set(&|set| set.timer = timer);
        }
        Entry::Day(day, _) if day.begins_s().is_none() => return false,
        Entry::Day(day, _) => set(&|set| set.day = Some(day)),
        Entry::Clock(clock, _) => set(&|set| set.clock = Some(clock)),
        Entry::Counts(_) | Entry::Time(..) | Entry::Begins(_) => {}
    }
    true
}

/// What the key that takes back does to the words of message `number`: it clears them, and pressed again
/// brings them back. ENT then deletes the message.
pub(super) fn clear(scheduler: &Scheduler, number: usize, entry: Option<Entry>) -> Option<Entry> {
    let is_there = !scheduler.get(number).words.is_empty();
    (entry.is_none() && is_there).then_some(Entry::Words([b' '; LETTERS], 0))
}

#[cfg(test)]
mod tests;
