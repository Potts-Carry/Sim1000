// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the distance measuring equipment follows and the last frequency it was paired with: 02177-03b#s4-3-dme-tuning.

use serde::{Deserialize, Serialize};

/// Which navigation radio the distance measuring equipment follows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Follows {
    /// Paired with the first navigation radio. Basis of being first: assumed.
    #[default]
    First,
    /// Paired with the second navigation radio.
    Second,
    /// Kept on the last frequency that was selected.
    Hold,
}

impl Follows {
    /// Every choice in the order of the tuning list.
    pub const ALL: [Self; 3] = [Self::First, Self::Second, Self::Hold];

    /// What is written for this choice.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::First => "NAV1",
            Self::Second => "NAV2",
            Self::Hold => "HOLD",
        }
    }

    /// The choice `clicks` away in the list, stopping at both ends.
    #[must_use]
    pub const fn stepped(self, clicks: i8) -> Self {
        let now = match self {
            Self::First => 0_i8,
            Self::Second => 1_i8,
            Self::Hold => 2_i8,
        };
        let next = now.saturating_add(clicks);
        if next <= 0 {
            Self::First
        } else if next == 1 {
            Self::Second
        } else {
            Self::Hold
        }
    }
}

/// The saved DME pairing mode and its last paired frequency in kilohertz.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Pairing {
    /// Whether it follows the first radio, the second, or holds.
    pub follows: Follows,
    /// The last frequency it was paired with, in kilohertz.
    pub khz: Option<u32>,
}

impl Pairing {
    /// Follows the active frequency of the chosen radio. On hold the frequency stays as it was.
    pub(crate) const fn follow(&mut self, active: [Option<u32>; 2]) {
        let chosen = match self.follows {
            Follows::First => active[0],
            Follows::Second => active[1],
            Follows::Hold => None,
        };
        if let Some(khz) = chosen {
            self.khz = Some(khz);
        }
    }
}
