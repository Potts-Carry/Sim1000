// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The messages that have come: those that the crew has left for a later time, and those of the system.
//!
//! Not here yet: all messages of the system but that of the timer.

use crate::utility::{MESSAGES, Scheduler, Words};

/// The most that can be there at a time.
pub const MOST: usize = MESSAGES + 1;

/// A message that has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Came {
    /// The crew has left it for this time.
    Scheduled {
        /// Its number, from one.
        number: usize,
        /// What it says.
        words: Words,
    },
    /// The timer of the crew has run out.
    TimerExpired,
}

/// Whether the crew has acknowledged a message of the system that has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Notice {
    Waits,
    Read,
}

/// All of them. The default has none.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Messages {
    /// Those of the crew.
    pub(crate) scheduler: Scheduler,
    timer: Option<Notice>,
}

impl Messages {
    /// The timer of the crew has run out.
    pub(crate) const fn timer_expires(&mut self) {
        self.timer = Some(Notice::Waits);
    }

    /// Whether one has come that the crew has not acknowledged.
    pub(crate) fn calls(&self) -> bool {
        self.scheduler.calls() || self.timer == Some(Notice::Waits)
    }

    /// Acknowledges everything that has come.
    pub(crate) fn acknowledge(&mut self) {
        self.scheduler.acknowledge();
        self.timer = self.timer.map(|_| Notice::Read);
    }

    /// Deletes what has come and was acknowledged.
    pub(crate) fn delete_read(&mut self) {
        self.scheduler.delete_read();
        self.timer = self.timer.filter(|timer| *timer != Notice::Read);
    }

    /// Those that have come and were not deleted, in the order of the window. That those of the crew are
    /// the first is assumed.
    pub(crate) fn came(&self) -> impl Iterator<Item = Came> + use<> {
        let timer = self.timer.map(|_| Came::TimerExpired);
        self.scheduler.came().chain(timer)
    }
}
