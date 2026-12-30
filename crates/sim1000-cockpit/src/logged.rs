// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What is written down of the flight, for a card.

use std::collections::VecDeque;
use std::time::{SystemTime, UNIX_EPOCH};

use sim1000_avionics::flight_log::{Head, Logged};
use tracing::warn;

/// So many lines wait for a host that does not take them, which are those of a minute.
pub(crate) const MOST_LINES: usize = 60;

/// A line for the card, without its end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoggedLine {
    /// What stands before it.
    pub begins: Option<NewFile>,
    /// The line itself.
    pub line: String,
}

/// A file that begins.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewFile {
    /// Its name.
    pub name: String,
    /// The line at its head.
    pub head: String,
}

impl LoggedLine {
    /// The deck lends what it says for no longer than its step.
    pub(crate) fn of(logged: Logged<'_>) -> Self {
        let begins = logged.begins.map(|name| NewFile {
            name: name.as_str().to_owned(),
            head: Head.to_string(),
        });
        Self {
            begins,
            line: logged.line.to_string(),
        }
    }
}

/// The lines that wait for the host.
#[derive(Debug, Default)]
pub struct Waiting {
    lines: VecDeque<LoggedLine>,
    /// So many have given way since the host has taken them last.
    lost: u64,
}

impl Waiting {
    /// Creates an empty queue.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            lines: VecDeque::new(),
            lost: 0,
        }
    }

    /// Pushes a flight-log line borrowed from the deck during a step.
    pub fn push_logged(&mut self, logged: Logged<'_>) {
        self.push(LoggedLine::of(logged));
    }

    /// Puts this `line` behind the others. The first one gives way where there is no more room, and the file that was
    /// to begin with it begins with the next.
    pub(crate) fn push(&mut self, line: LoggedLine) {
        self.lines.push_back(line);
        while self.lines.len() > MOST_LINES {
            let begins = self.lines.pop_front().and_then(|gone| gone.begins);
            self.lost = self.lost.wrapping_add(1);
            if let Some(first) = self.lines.front_mut() {
                first.begins = first.begins.take().or(begins);
            }
        }
    }

    /// All of them, for the host. The log tells how many have given way before it came.
    pub fn take(&mut self) -> impl Iterator<Item = LoggedLine> {
        let lost = std::mem::take(&mut self.lost);
        if lost > 0 {
            warn!(
                lines = lost,
                "nobody has fetched the data of the flight in time, and so much of it is lost"
            );
        }
        self.lines.drain(..)
    }
}

/// What the clock of this computer tells, in seconds since 1970. One that is set before that tells the beginning.
#[must_use]
pub fn clock_s() -> f64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0.0, |since| since.as_secs_f64())
}

#[cfg(test)]
mod tests;
