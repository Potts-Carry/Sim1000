// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window of the flight display for the messages of the system, and the softkey that opens it.
//!
//! Not here yet: every message but those that the crew has scheduled, and with that their order by weight
//! and a list that is longer than its window.

use crate::engine_strip::Counted;
use crate::messages::{Came, MOST, Messages};
use crate::softkeys::levels::{KeyState, Look, Row};

/// The softkey, and what stands on it while a message waits for the crew.
pub(crate) const KEY: &str = "Alerts";
const CALLS: &str = "Message";

/// The window as it is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AlertsWindow {
    /// The messages from the top.
    pub messages: [Option<Came>; MOST],
    /// Which of them is selected, from zero. There may be none there.
    pub selected: usize,
}

/// The window, open or not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Alerts {
    /// The line that is selected in the open window.
    open: Option<usize>,
}

impl Alerts {
    /// Presses the softkey. While a message waits it opens the window and acknowledges the message; otherwise
    /// it opens the window, or closes it and deletes what was read.
    pub(crate) fn press(&mut self, messages: &mut Messages) {
        if self.open.is_some() && !messages.calls() {
            self.open = None;
            messages.delete_read();
        } else {
            self.open = self.open.or(Some(0));
            messages.acknowledge();
        }
    }

    /// Closes the window. The messages stay as they are.
    pub(crate) const fn close(&mut self) {
        self.open = None;
    }

    /// Turns the knob: it selects another message in the open window. Basis of that it does not go beyond
    /// the first and the last: assumed, as with the pages.
    pub(crate) fn turn(&mut self, clicks: i8, messages: &Messages) {
        if let Some(line) = &mut self.open {
            let last = messages.came().count().saturating_sub(1);
            *line = line.saturating_add_signed(isize::from(clicks)).min(last);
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

    /// The window, if it is open.
    pub(crate) fn window(self, messages: &Messages) -> Option<AlertsWindow> {
        let selected = self.open?;
        let mut lines = [None; MOST];
        for (place, came) in lines.iter_mut().zip(messages.came()) {
            *place = Some(came);
        }
        Some(AlertsWindow {
            messages: lines,
            selected,
        })
    }
}

#[cfg(test)]
mod tests;
