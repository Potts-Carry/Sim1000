// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! How the knob goes from page to page: 02177-03b#s1-4-page-navigation.

use core::time::Duration;

use serde::{Deserialize, Serialize};

use super::limits::{LONGEST_S, SHORTEST_S, seconds};

/// What the crew sets of the window with the groups of the pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PageNavigation {
    /// The click that opens the window goes on to another page as well.
    pub changes_at_once: bool,
    /// How many seconds the window stays after the last click.
    #[serde(deserialize_with = "seconds")]
    pub seconds: u8,
}

impl PageNavigation {
    /// How long the window stays after the last click.
    pub(crate) const fn time(self) -> Duration {
        Duration::from_secs(self.seconds as u64)
    }

    /// Keeps it open so many seconds longer, and not beyond the ends.
    pub(crate) fn lengthen(&mut self, by: i8) {
        let to = self.seconds.saturating_add_signed(by);
        self.seconds = to.clamp(SHORTEST_S, LONGEST_S);
    }

    /// Whether it can be made shorter, and whether it can be made longer.
    #[must_use]
    pub const fn ways(self) -> [bool; 2] {
        [self.seconds > SHORTEST_S, self.seconds < LONGEST_S]
    }
}

/// As 02177-03b#fig-1-14 shows it.
impl Default for PageNavigation {
    fn default() -> Self {
        Self {
            changes_at_once: false,
            seconds: 3,
        }
    }
}
