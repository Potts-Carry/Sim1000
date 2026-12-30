// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What is written down of the flight, for a card.

use std::collections::VecDeque;
use std::time::{SystemTime, UNIX_EPOCH};

use sim1000_avionics::flight_log::{Head, Logged};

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

/// Puts this `line` behind those that wait. The first one gives way where there is no more room, and the file that was
/// to begin with it begins with the next.
pub(crate) fn wait(lines: &mut VecDeque<LoggedLine>, line: LoggedLine) {
    lines.push_back(line);
    while lines.len() > MOST_LINES {
        let begins = lines.pop_front().and_then(|gone| gone.begins);
        if let Some(first) = lines.front_mut() {
            first.begins = first.begins.take().or(begins);
        }
    }
}

/// What the clock of this computer tells, in seconds since 1970. One that is set before that tells the beginning.
pub(crate) fn clock_s() -> f64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0.0, |since| since.as_secs_f64())
}
