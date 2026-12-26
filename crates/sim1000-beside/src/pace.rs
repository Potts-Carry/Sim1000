// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! When a picture is due.

use std::time::{Duration, Instant};

/// Says when to draw. Pictures follow each other after `least` at the earliest, but what the crew has done is
/// shown at once.
///
/// Between two pictures that show something the crew has done there is that time too. So a knob that is turned
/// fast brings one picture at once, and then no more than there are without a hand on it.
#[derive(Debug)]
pub struct Pace {
    least: Duration,
    /// When the last picture was due.
    drawn: Option<Instant>,
    /// When the last one was that showed something the crew had done.
    answered: Option<Instant>,
    /// The crew has done something that no picture shows yet.
    is_owed: bool,
}

impl Pace {
    /// Nothing has been drawn yet.
    pub const fn new(least: Duration) -> Self {
        Self {
            least,
            drawn: None,
            answered: None,
            is_owed: false,
        }
    }

    /// Whether a picture is due `now`, which is then to be drawn. `has_acted` says that the last turn took
    /// something the crew has done.
    pub fn is_due(&mut self, now: Instant, has_acted: bool) -> bool {
        self.is_owed |= has_acted;
        let is_over = |since: Option<Instant>| {
            since.is_none_or(|since| now.saturating_duration_since(since) >= self.least)
        };
        let is_due = is_over(self.drawn) || self.is_owed && is_over(self.answered);
        if is_due {
            self.drawn = Some(now);
            if std::mem::take(&mut self.is_owed) {
                self.answered = Some(now);
            }
        }
        is_due
    }
}

#[cfg(test)]
mod tests;
