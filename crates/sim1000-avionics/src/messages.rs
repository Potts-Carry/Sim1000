// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The messages that have come: those that the crew has left for a later time, and those of the system.
//!
//! Not here yet: the messages of the system that [`system_messages`] and [`faults`](crate::faults) name as missing.

use core::ops::Range;

use crate::faults::Fault;
use crate::system_messages::{self, SystemMessage, SystemMessages};
use crate::utility::{MESSAGES, Scheduler, Words};

/// The most that can be there at a time, beside those of the faults.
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
    /// A unit reports this of itself.
    Fault(Fault),
}

/// How far the crew is with a message that has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Notice {
    /// It has not stood in the window yet.
    Waits,
    /// It stood there, and the crew has not acknowledged it.
    Seen,
    /// It was acknowledged, and stands in the open window until that is closed.
    Read,
    /// The window was closed over it. Only one that a unit causes stays then, for as long as its cause.
    Left,
}

impl Notice {
    /// The crew has not acknowledged it.
    const fn calls(self) -> bool {
        matches!(self, Self::Waits | Self::Seen)
    }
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

    /// How far the crew is with each of [those that have come](Self::came), in their order.
    fn notices(&self) -> impl Iterator<Item = &Notice> {
        let system = self.system.notices.iter().chain(&self.system.faults.0);
        let scheduled = self.scheduler.notices();
        system.flatten().chain(scheduled).chain(&self.timer)
    }

    /// The same, to change them.
    fn notices_mut(&mut self) -> impl Iterator<Item = &mut Notice> {
        let system = self.system.notices.iter_mut();
        let system = system.chain(&mut self.system.faults.0).flatten();
        let scheduled = self.scheduler.notices_mut();
        system.chain(scheduled).chain(&mut self.timer)
    }

    /// The place of the first one that the crew has not acknowledged.
    pub(crate) fn first_that_calls(&self) -> Option<usize> {
        self.notices().position(|notice| notice.calls())
    }

    /// Whether one has come that the crew has not acknowledged.
    pub(crate) fn calls(&self) -> bool {
        self.first_that_calls().is_some()
    }

    /// The crew sees those at these places.
    pub(crate) fn look(&mut self, places: Range<usize>) {
        let seen = self.notices_mut().skip(places.start).take(places.len());
        for notice in seen.filter(|notice| **notice == Notice::Waits) {
            *notice = Notice::Seen;
        }
    }

    /// Acknowledges every one that the crew has seen, and none that it has not.
    pub(crate) fn acknowledge_seen(&mut self) {
        let seen = self.notices_mut().filter(|notice| **notice == Notice::Seen);
        seen.for_each(|notice| *notice = Notice::Read);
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
        let faults = self.system.faults().iter().map(Came::Fault);
        let units = system.chain(faults);
        units.chain(self.scheduler.came()).chain(timer)
    }
}
