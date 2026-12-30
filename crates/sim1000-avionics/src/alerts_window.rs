// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window of the flight display for the messages of the system, and the softkey that opens it.
//!
//! Not here yet: the order of the messages by weight, which nobody has published.

use avionics_base::readings::Degrees;

use crate::engine_strip::Counted;
use crate::faults::Faults;
use crate::messages::{Came, MOST, Messages};
use crate::setup::North;
use crate::softkeys::levels::{KeyState, Look, Row};

/// The softkey, and what stands on it while a message waits for the crew.
pub(crate) const KEY: &str = "Alerts";
const CALLS: &str = "Message";

/// So many messages stand in the window at a time.
pub const LINES: usize = 3;

/// The window as it is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AlertsWindow {
    /// The messages, but for those of the faults, in their order.
    pub messages: [Option<Came>; MOST],
    /// The faults that have a message. There can be many, and each is known by its place alone.
    pub faults: Faults,
    /// So many of them are away above. The next [`LINES`] of them stand in the window.
    pub above: usize,
    /// Which of them is selected, from zero. There may be none there.
    pub selected: usize,
}

impl Default for AlertsWindow {
    fn default() -> Self {
        Self {
            messages: [None; MOST],
            faults: Faults::NONE,
            above: 0,
            selected: 0,
        }
    }
}

impl AlertsWindow {
    /// All messages from the top. Those of the faults stand behind the others that units cause.
    pub fn all(&self) -> impl Iterator<Item = Came> + Clone {
        let others = self.messages.iter().flatten().copied();
        let is_system = |came: &Came| matches!(came, Came::System(_));
        let system = others.clone().filter(is_system);
        let rest = others.filter(move |came| !is_system(came));
        system
            .chain(self.faults.iter().map(Came::Fault))
            .chain(rest)
    }
}

/// The open window: how many messages are away above, and which is selected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Open {
    above: usize,
    selected: usize,
}

impl Open {
    /// Where it stands with so many messages: none of them goes on behind the last one, and the selected one is
    /// in sight. It is scrolled only as far as that needs. Basis of that: assumed, requirement ANN-351.
    fn within(self, count: usize) -> Self {
        let selected = self.selected.min(count.saturating_sub(1));
        let lowest = selected.saturating_sub(LINES - 1);
        let above = self.above.min(count.saturating_sub(LINES));
        Self {
            above: above.max(lowest).min(selected),
            selected,
        }
    }
}

/// The window, open or not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Alerts {
    open: Option<Open>,
}

impl Alerts {
    /// Presses the softkey. While a message calls the crew, that acknowledges what stands or stood in the window,
    /// and goes to the first one that did not, which it acknowledges with those that come into sight beside it.
    /// Otherwise it opens the window, or closes it and deletes what was read.
    pub(crate) fn press(&mut self, messages: &mut Messages) {
        if self.open.is_some() && !messages.calls() {
            self.open = None;
            messages.delete_read();
            return;
        }
        // Behind a window that is closed the crew reads nothing: what stood there comes into sight again.
        if self.open.is_some() {
            messages.acknowledge_seen();
        }
        self.open = self.open.or(Some(Open::default()));
        if let Some(first) = messages.first_that_calls() {
            self.open = Some(Open {
                above: first,
                selected: first,
            });
            self.follow(messages);
            messages.acknowledge_seen();
        }
    }

    /// Goes on with the messages, of which the crew sees those that stand in the open window.
    pub(crate) fn follow(&mut self, messages: &mut Messages) {
        if let Some(open) = &mut self.open {
            *open = open.within(messages.came().count());
            messages.look(open.above..open.above.saturating_add(LINES));
        }
    }

    /// Whether the window is open.
    pub(crate) const fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// Closes the window. The messages stay as they are.
    pub(crate) const fn close(&mut self) {
        self.open = None;
    }

    /// Turns the knob: it selects another message in the open window. Basis of that it does not go beyond
    /// the first and the last: assumed, as with the pages.
    pub(crate) fn turn(&mut self, clicks: i8, messages: &Messages) {
        if let Some(open) = &mut self.open {
            let turned = Open {
                selected: open.selected.saturating_add_signed(isize::from(clicks)),
                ..*open
            };
            *open = turned.within(messages.came().count());
        }
    }

    /// How the softkey stands. It is marked as long as there are messages or alerts for the crew, whether its
    /// window is open or not.
    pub(crate) fn state(counted: &Counted) -> KeyState {
        let has_messages = counted.utility.messages().came().next().is_some();
        if has_messages || counted.crew.alerts.all().next().is_some() {
            KeyState::Calls
        } else {
            KeyState::Ready
        }
    }

    /// Has the softkey call the crew while a message waits. It flashes, and `is_dark` is one half of that.
    pub(crate) fn call(row: &mut Row, messages: &Messages, is_dark: bool) {
        if !messages.calls() {
            return;
        }
        for key in row.iter_mut().flatten().filter(|key| key.label == KEY) {
            key.label = CALLS;
            key.look = if is_dark { Look::Plain } else { Look::Marked };
        }
    }

    /// The window, if it is open, with its directions counted from this `north`. Magnetic north lies `east` of true
    /// north.
    pub(crate) fn window(
        self,
        messages: &Messages,
        north: North,
        east: Option<Degrees>,
    ) -> Option<AlertsWindow> {
        let Open { above, selected } = self.open?;
        let mut lines = [None; MOST];
        let came = messages.came();
        let others = came.filter(|came| !matches!(came, Came::Fault(_)));
        for (place, came) in lines.iter_mut().zip(others) {
            *place = Some(match came {
                Came::System(message) => Came::System(message.seen_from(north, east)),
                came => came,
            });
        }
        Some(AlertsWindow {
            messages: lines,
            faults: messages.system.faults(),
            above,
            selected,
        })
    }
}

#[cfg(test)]
mod tests;
