// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! How far before the end of its flight the crew wants to hear of it: 02177-03b#s5-5-arrival-alerts.

use serde::{Deserialize, Serialize};

use super::limits::{FARTHEST, at_most};

/// The alert. That it begins as in the first picture of 02177-03b#fig-1-14 is assumed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ArrivalAlert {
    /// Whether it is wanted.
    pub is_on: bool,
    /// How far before the end, in tenths of a nautical mile.
    #[serde(deserialize_with = "at_most::<FARTHEST, _>")]
    pub tenths_nm: u16,
}

impl ArrivalAlert {
    /// How far before the end, in nautical miles.
    #[must_use]
    pub fn distance_nm(self) -> f64 {
        f64::from(self.tenths_nm) / 10.0
    }
}

impl Default for ArrivalAlert {
    fn default() -> Self {
        Self {
            is_on: true,
            tenths_nm: 10,
        }
    }
}
