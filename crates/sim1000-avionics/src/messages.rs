// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The messages that have come: those that the crew has left for a later time, and those of the system.
//!
//! Not here yet: the messages of the system that [`system_messages`] names as missing.

use crate::system_messages::{self, SystemMessage, SystemMessages};
use crate::utility::{MESSAGES, Scheduler, Words};

/// The most that can be there at a time.
pub const MOST: usize = MESSAGES + 1 + system_messages::MOST;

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
    /// The system tells what a unit says, or no longer says.
    System(SystemMessage),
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
    /// Those that the units cause.
    pub(crate) system: SystemMessages,
}

impl Messages {
    /// The timer of the crew has run out.
    pub(crate) const fn timer_expires(&mut self) {
        self.timer = Some(Notice::Waits);
    }

    /// Whether one has come that the crew has not acknowledged.
    pub(crate) fn calls(&self) -> bool {
        self.scheduler.calls() || self.timer == Some(Notice::Waits) || self.system.calls()
    }

    /// Acknowledges everything that has come.
    pub(crate) fn acknowledge(&mut self) {
        self.scheduler.acknowledge();
        self.timer = self.timer.map(|_| Notice::Read);
        self.system.acknowledge();
    }

    /// Deletes what has come and was acknowledged. What the units cause stays for as long as its cause.
    pub(crate) fn delete_read(&mut self) {
        self.scheduler.delete_read();
        self.timer = self.timer.filter(|timer| *timer != Notice::Read);
        self.system.delete_read();
    }

    /// Those that have come and were not deleted, in the order of the window. That those of the system are
    /// the first, and the timer the last, is assumed.
    pub(crate) fn came(&self) -> impl Iterator<Item = Came> + use<> {
        let timer = self.timer.map(|_| Came::TimerExpired);
        let system = self.system.came().map(Came::System);
        system.chain(self.scheduler.came()).chain(timer)
    }
}
