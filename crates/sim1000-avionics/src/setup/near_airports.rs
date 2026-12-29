// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Which airports the crew wants among the nearest: 02177-03b#s5-3-nearest-airport.

use avionics_base::navdata::{AirportCriteria, WantedSurface};
use serde::{Deserialize, Serialize};

use super::limits::{LONGEST_FT, at_most};

/// What a runway of the airport must be.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct NearAirports {
    /// What it is made of.
    pub surface: WantedSurface,
    /// How long it is at least, in feet.
    #[serde(deserialize_with = "at_most::<LONGEST_FT, _>")]
    pub runway_ft: u16,
}

impl NearAirports {
    /// What the database is asked for. That private airports are among them and heliports are not is assumed.
    pub(crate) fn criteria(self) -> AirportCriteria {
        AirportCriteria {
            surface: self.surface,
            runway_ft: f64::from(self.runway_ft),
            private: true,
            heliports: false,
        }
    }
}

impl Default for NearAirports {
    fn default() -> Self {
        Self {
            surface: WantedSurface::HardOnly,
            runway_ft: 3_000,
        }
    }
}
