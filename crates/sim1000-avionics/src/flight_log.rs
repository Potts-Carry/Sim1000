// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What is kept of a flight for later: a line each second, for a file that a spreadsheet can read.
//!
//! When a line is due, what stands in it and what a file is called is the deck's. A host has the card with the files:
//! it says at each step whether there is one, and writes down what [`Deck::log`](crate::deck::Deck::log) gives it.
//!
//! Not here yet: what the autopilot does. No unit tells the height above the ellipsoid, nor how far off a satellite
//! receiver may be at the most. The columns for all of that are there and empty.

use core::fmt::{self, Write as _};
use core::time::Duration;

use avionics_base::calendar::{self, Date};
use avionics_base::memory::Name;
use avionics_base::navdata::NavDb;
use avionics_base::readings::{Readings, UnitKind};
use avionics_base::time::Time;

use crate::engine_strip::Counted;
use crate::setup::TimeSetting;
use crate::unit::told;
use crate::waypoint_page::nearest_airport;

mod columns;
mod moment;

use columns::COLUMNS;
use moment::Moment;

/// How long it is from one line to the next.
const EVERY: Duration = Duration::from_secs(1);

/// The line at the head of a file: what stands in each column, and in which unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Head;

impl fmt::Display for Head {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        separated(f, |f, column| {
            f.write_str(column.name)?;
            if column.unit.is_empty() {
                return Ok(());
            }
            write!(f, " ({})", column.unit)
        })
    }
}

/// The line for one moment. What nobody knows is an empty cell, and never the figure of before.
pub struct Line<'a>(Moment<'a>);

impl fmt::Display for Line<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        separated(f, |f, column| (column.of)(&self.0).fmt(f))
    }
}

/// Writes each column with a comma between two of them.
fn separated(
    f: &mut fmt::Formatter<'_>,
    write: impl Fn(&mut fmt::Formatter<'_>, &columns::Column) -> fmt::Result,
) -> fmt::Result {
    for (place, column) in COLUMNS.iter().enumerate() {
        if place > 0 {
            f.write_char(',')?;
        }
        write(f, column)?;
    }
    Ok(())
}

/// What a file is called, without the folder.
pub type FileName = Name<48>;

/// What is to be written down after a step.
pub struct Logged<'a> {
    /// A new file of this name begins, with its [`Head`]. None: the line belongs to the one before.
    pub begins: Option<FileName>,
    /// The line.
    pub line: Line<'a>,
}

/// A line that is due.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Due {
    /// It is the first one in its file.
    First,
    /// It goes under the one before.
    Next,
}

/// When the lines are due. The default has no card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Log {
    has_card: bool,
    /// When the next line is due. None while nothing is written.
    next: Option<Time>,
    has_begun: bool,
    due: Option<Due>,
}

impl Log {
    /// Goes on to `now`, with a card or without one, on a multi-function display that `is_on` or not.
    ///
    /// The first line comes a second after the power, and names the file: in the step in which the power comes no unit
    /// has told anything yet, and the file would be called after no airport. Basis: assumed.
    pub(crate) fn step(&mut self, now: Time, has_card: bool, is_on: bool) {
        *self = Self {
            has_card,
            due: None,
            ..*self
        };
        if !(has_card && is_on) {
            self.next = None;
            self.has_begun = false;
            return;
        }
        let after = now.after(EVERY);
        // On a clock that was set back the next line would be far away.
        let next = self.next.filter(|next| *next <= after);
        let Some(next) = next.filter(|next| *next <= now) else {
            self.next = next.or(Some(after));
            return;
        };
        self.due = Some(if self.has_begun {
            Due::Next
        } else {
            Due::First
        });
        self.has_begun = true;
        // One second after the last, so that what a step is late does not add up, but no line comes twice.
        self.next = Some(
            Some(next.after(EVERY))
                .filter(|next| *next > now)
                .unwrap_or(after),
        );
    }

    /// Whether there is a card, so that data is written to it.
    pub(crate) const fn has_card(&self) -> bool {
        self.has_card
    }
}

/// The day and the time of it where the aircraft is, by the clock that the crew has set.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Local {
    date: Option<Date>,
    /// Since midnight.
    time: Option<Duration>,
}

impl Local {
    /// By what the receiver tells. It may tell the time and not the day.
    fn told(now: Time, readings: &Readings<'_>, counted: &Counted) -> Self {
        let setting = counted.setup.time.local();
        let Some(utc) = counted.utility.time_of_day() else {
            return Self::default();
        };
        let message = told(readings.utc, UnitKind::SatelliteReceiver, 1, now);
        Self {
            date: setting.date(&message, utc),
            time: setting.time_of_day(utc),
        }
    }

    /// By a clock that counts the seconds since 1970 in universal time.
    fn at(unix_s: f64, setting: TimeSetting) -> [u32; 6] {
        let local = unix_s + f64::from(setting.offset_min) * 60.0;
        let Date { year, month, day } = Date::of(local);
        let [hour, minute, second] = calendar::time_of_day(local);
        let year = year.rem_euclid(100).unsigned_abs();
        [year, u32::from(month), u32::from(day), hour, minute, second]
    }

    /// The figures of a file's name, when the whole is known.
    fn figures(self) -> Option<[u32; 6]> {
        let (date, time) = (self.date?.begins_s()?, self.time?);
        Some(Self::at(date + time.as_secs_f64(), TimeSetting::default()))
    }
}

/// Only the letters and the figures of a text: nothing in it ends a cell or leads to another folder.
struct Plain<'a>(&'a str);

impl fmt::Display for Plain<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut plain = self.0.chars().filter(char::is_ascii_alphanumeric);
        plain.try_for_each(|letter| f.write_char(letter))
    }
}

impl Counted {
    /// What is due after the step to `now`: see [`Deck::log`](crate::deck::Deck::log).
    pub(crate) fn logged<'a>(
        &'a self,
        now: Time,
        readings: &'a Readings<'a>,
        database: &dyn NavDb,
        clock_s: f64,
    ) -> Option<Logged<'a>> {
        let due = self.utility.log.due?;
        let line = Line(Moment::new(now, readings, self));
        let begins = (due == Due::First).then(|| {
            let local = line.0.local.figures();
            let local = local.unwrap_or_else(|| Local::at(clock_s, self.setup.time));
            // What is only reckoned is no place where the aircraft was.
            let near = line.0.ground.at.map(|at| nearest_airport(at, database));
            // Of a database that cannot be read nobody knows the nearest one.
            let near = near.and_then(|found| found.ok().flatten());
            let near = near.as_ref().map_or("", |airport| airport.ident.as_str());
            file_name(local, near)
        });
        Some(Logged { begins, line })
    }
}

/// The name of a file that begins at this time, near this airport.
fn file_name([year, month, day, hour, minute, second]: [u32; 6], near: &str) -> FileName {
    let near = Plain(near);
    let written = FileName::written(format_args!(
        "log_{year:02}{month:02}{day:02}_{hour:02}{minute:02}{second:02}_{near}.csv"
    ));
    // It has room for the longest there is.
    written.unwrap_or_default()
}

#[cfg(test)]
mod tests;
