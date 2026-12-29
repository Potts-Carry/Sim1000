// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Where the crew wants to be reminded of the altimeter setting: 02177-03b#s2-4-baro-transition-alerts.

use serde::{Deserialize, Serialize};

use super::limits::{HIGHEST_FT, HIGHEST_LEVEL, alert};

/// One of the two alerts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransitionAlert {
    /// Whether it is wanted.
    pub is_on: bool,
    /// Where it is: feet, or a flight level, which is hundreds of feet by the standard pressure.
    pub at: u16,
}

/// Both of them. That they begin as in the first picture of 02177-03b#fig-1-14 is assumed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Transition {
    /// The one on the way up, at the transition altitude in feet.
    #[serde(deserialize_with = "alert::<HIGHEST_FT, _>")]
    pub altitude: TransitionAlert,
    /// The one on the way down, at the transition level.
    #[serde(deserialize_with = "alert::<HIGHEST_LEVEL, _>")]
    pub level: TransitionAlert,
}

impl Default for Transition {
    fn default() -> Self {
        Self {
            altitude: TransitionAlert {
                is_on: true,
                at: 18_000,
            },
            level: TransitionAlert {
                is_on: true,
                at: 180,
            },
        }
    }
}
