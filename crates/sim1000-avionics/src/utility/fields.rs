// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The cursor on the page, and what the crew enters with it.

use core::time::Duration;

use avionics_systems::timers::{Counts, TimerCommand};

use avionics_base::calendar::Date;

use super::plans::{self, Letters, Part};
use super::scheduler::{Kind, MESSAGES};
use super::{Begins, Utility};

/// Where the cursor can stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Field {
    /// Which way the timer counts.
    #[default]
    Counts,
    /// From where it counts.
    Time,
    /// What starts it, stops it and sets it back.
    Button,
    /// From when on the time of the flight is counted.
    Flight,
    /// What counts as the departure.
    Departure,
    /// A part of the message of this number, from zero.
    Scheduled(usize, Part),
}

/// The fields in the order of the large ring.
const FIELDS: [Field; 5 + 4 * MESSAGES] = [
    Field::Counts,
    Field::Time,
    Field::Button,
    Field::Flight,
    Field::Departure,
    Field::Scheduled(0, Part::Words),
    Field::Scheduled(0, Part::Kind),
    Field::Scheduled(0, Part::Time),
    Field::Scheduled(0, Part::Clock),
    Field::Scheduled(1, Part::Words),
    Field::Scheduled(1, Part::Kind),
    Field::Scheduled(1, Part::Time),
    Field::Scheduled(1, Part::Clock),
    Field::Scheduled(2, Part::Words),
    Field::Scheduled(2, Part::Kind),
    Field::Scheduled(2, Part::Time),
    Field::Scheduled(2, Part::Clock),
    Field::Scheduled(3, Part::Words),
    Field::Scheduled(3, Part::Kind),
    Field::Scheduled(3, Part::Time),
    Field::Scheduled(3, Part::Clock),
];

/// How far each figure of the hours, the minutes and the seconds goes.
const HIGHEST: [u8; 6] = [9, 9, 5, 9, 5, 9];
/// The seconds that a one stands for at each place.
const WORTH: [u32; 6] = [36_000, 3_600, 600, 60, 10, 1];

/// What the crew has chosen and not confirmed yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entry {
    /// Which way the timer is to count.
    Counts(Counts),
    /// From where it is to count: its figures, and at which of them the cursor stands, from zero.
    Time([u8; 6], usize),
    /// When a count is to begin.
    Begins(Begins),
    /// What a message is to say, and at which letter the cursor stands.
    Words(Letters, usize),
    /// When a message is to come.
    Kind(Kind),
    /// From where its timer is to run down: the figures, and at which of them the cursor stands.
    Timer([u8; 7], usize),
    /// The day of an event, and whether the cursor stands on the day, the month or the year.
    Day(Date, usize),
    /// Its hour and its minute, and at which of them the cursor stands.
    Clock([u8; 2], usize),
}

impl Entry {
    /// The place of the cursor in it, and how many places there are. None where it stands on the whole.
    const fn place(&mut self) -> Option<(&mut usize, usize)> {
        match self {
            Self::Counts(_) | Self::Begins(_) | Self::Kind(_) => None,
            Self::Time(figures, place) => Some((place, figures.len())),
            Self::Words(letters, place) => Some((place, letters.len())),
            Self::Timer(figures, place) => Some((place, figures.len())),
            Self::Day(_, place) => Some((place, 3)),
            Self::Clock(both, place) => Some((place, both.len())),
        }
    }
}

/// The cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Cursor {
    /// Where it stands.
    pub field: Field,
    /// What is entered there.
    pub entry: Option<Entry>,
    /// It is in the dark half of its flashing.
    pub is_dark: bool,
}

/// What ENT does on the button of the timer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Button {
    /// It starts the timer.
    #[default]
    Start,
    /// It stops it.
    Stop,
    /// It sets it back.
    Reset,
}

impl Button {
    /// What stands on it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Start => "Start?",
            Self::Stop => "Stop?",
            Self::Reset => "Reset?",
        }
    }
}

/// The name of a direction on the page.
#[must_use]
pub const fn direction(counts: Counts) -> &'static str {
    match counts {
        Counts::Up => "Up",
        Counts::Down => "Dn",
    }
}

/// The figures of a time, with no more than 99 hours.
#[must_use]
pub fn figures(time: Duration) -> [u8; 6] {
    parted(time, WORTH, HIGHEST)
}

/// The figures of a time, where a one at each place is worth so many seconds.
pub(super) fn parted<const N: usize>(time: Duration, worth: [u32; N], highest: [u8; N]) -> [u8; N] {
    let mut left = time.as_secs();
    let mut figures = [0; N];
    for ((figure, worth), highest) in figures.iter_mut().zip(worth).zip(highest) {
        let worth = u64::from(worth);
        let many = left.checked_div(worth).unwrap_or_default();
        let shown = many.min(u64::from(highest));
        *figure = u8::try_from(shown).unwrap_or(highest);
        left = left.saturating_sub(shown.saturating_mul(worth));
    }
    figures
}

/// The time that these figures are.
pub(super) fn together<const N: usize>(figures: [u8; N], worth: [u32; N]) -> Duration {
    let seconds = figures
        .iter()
        .zip(worth)
        .map(|(figure, worth)| u64::from(*figure).saturating_mul(u64::from(worth)));
    Duration::from_secs(seconds.sum())
}

/// So many clicks from the first of two, or from the second, with no way beyond them.
fn other<T: Copy + PartialEq>([first, second]: [T; 2], is: T, clicks: i8) -> T {
    match clicks {
        0 => is,
        1.. => second,
        _ => first,
    }
}

impl Field {
    /// Whether the page has it. Only an event has a time of day.
    fn is_in(self, utility: &Utility) -> bool {
        match self {
            Self::Scheduled(number, Part::Clock) => {
                utility.messages.scheduler.get(number).kind == Kind::Event
            }
            _ => true,
        }
    }
}

impl Cursor {
    /// Turns the large ring: to another field, or to another figure of a time that is being entered. What
    /// was chosen in the field and not confirmed is lost.
    pub(crate) fn large(&mut self, clicks: i8, utility: &Utility) {
        let clicks = isize::from(clicks);
        if let Some((place, many)) = self.entry.as_mut().and_then(Entry::place) {
            *place = place
                .saturating_add_signed(clicks)
                .min(many.saturating_sub(1));
            return;
        }
        let fields = || FIELDS.iter().filter(|field| field.is_in(utility));
        let place = fields().position(|field| *field == self.field);
        let last = fields().count().saturating_sub(1);
        let to = place.unwrap_or_default().saturating_add_signed(clicks);
        if let Some(field) = fields().nth(to.min(last)) {
            self.field = *field;
            self.entry = None;
        }
    }

    /// Turns the small ring: it chooses what stands in the field, or the figure at the cursor.
    pub(crate) fn small(&mut self, clicks: i8, utility: &Utility) {
        let [flight, departure] = utility.begins;
        let begins = |is, entry| match entry {
            Some(Entry::Begins(chosen)) => chosen,
            _ => is,
        };
        let either = [Begins::PowerOn, Begins::InAir];
        self.entry = match (self.field, self.entry) {
            (Field::Counts, entry) => {
                let is = match entry {
                    Some(Entry::Counts(chosen)) => chosen,
                    _ => utility.counts,
                };
                Some(Entry::Counts(other([Counts::Up, Counts::Down], is, clicks)))
            }
            (Field::Time, entry) => {
                let (mut figures, place) = match entry {
                    Some(Entry::Time(figures, place)) => (figures, place),
                    _ => (figures(utility.generic.shown().time), 0),
                };
                if let Some((figure, highest)) = figures.iter_mut().zip(HIGHEST).nth(place) {
                    *figure = turned(*figure, highest, clicks);
                }
                Some(Entry::Time(figures, place))
            }
            (Field::Button, _) => None,
            (Field::Flight, entry) => {
                Some(Entry::Begins(other(either, begins(flight, entry), clicks)))
            }
            (Field::Departure, entry) => Some(Entry::Begins(other(
                either,
                begins(departure, entry),
                clicks,
            ))),
            (Field::Scheduled(number, part), entry) => {
                let at = (number, part);
                Some(plans::choose(
                    &utility.messages.scheduler,
                    at,
                    entry,
                    clicks,
                ))
            }
        };
    }

    /// Presses the key that takes back.
    pub(crate) fn clear(&mut self, utility: &Utility) {
        self.entry = match self.field {
            Field::Scheduled(number, Part::Words) => {
                plans::clear(&utility.messages.scheduler, number, self.entry)
            }
            _ => None,
        };
    }

    /// Confirms what was entered, or presses the button. On a part of a message where nothing was entered
    /// it goes on to the next field.
    pub(crate) fn enter(&mut self, utility: &mut Utility) {
        if let Field::Scheduled(number, _) = self.field {
            match self.entry {
                Some(entry) if plans::confirm(&mut utility.messages.scheduler, number, entry) => {
                    self.entry = None;
                }
                Some(_) => {}
                None => self.large(1, utility),
            }
            return;
        }
        let [flight, departure] = &mut utility.begins;
        match (self.field, self.entry.take()) {
            (Field::Counts, Some(Entry::Counts(counts))) => {
                let from = utility.generic.shown().time;
                utility.set(from, counts);
            }
            (Field::Time, Some(Entry::Time(figures, _))) => {
                utility.set(together(figures, WORTH), utility.counts);
            }
            (Field::Flight, Some(Entry::Begins(begins))) => *flight = begins,
            (Field::Departure, Some(Entry::Begins(begins))) => *departure = begins,
            (Field::Button, _) => utility.press(),
            _ => {}
        }
    }
}

/// A figure so many clicks further, round from the highest to zero.
pub(crate) fn turned(figure: u8, highest: u8, clicks: i8) -> u8 {
    let round = i16::from(highest).saturating_add(1);
    let to = i16::from(figure).saturating_add(i16::from(clicks));
    let to = to.checked_rem_euclid(round).unwrap_or_default();
    u8::try_from(to).unwrap_or_default()
}

impl Utility {
    /// Sets the timer, which stands there until it is started.
    fn set(&mut self, from: Duration, counts: Counts) {
        self.counts = counts;
        self.button = Button::Start;
        self.generic.command(TimerCommand::Set { from, counts });
    }

    /// Does what stands on the button.
    fn press(&mut self) {
        let (command, next) = match self.button {
            Button::Start => (TimerCommand::Start, Button::Stop),
            Button::Stop => (TimerCommand::Stop, Button::Reset),
            // One that counts up goes back to zero and not to where it began: 02177-03b#s1-4-timers.
            Button::Reset if self.counts == Counts::Up => {
                let (from, counts) = (Duration::ZERO, Counts::Up);
                (TimerCommand::Set { from, counts }, Button::Start)
            }
            Button::Reset => (TimerCommand::Reset, Button::Start),
        };
        self.generic.command(command);
        self.button = next;
    }
}

#[cfg(test)]
mod tests;
