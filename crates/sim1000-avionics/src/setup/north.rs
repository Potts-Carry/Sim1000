// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The north from which the displays count their directions.
//!
//! Everything that is worked out, selected or handed on goes by the same north whatever the crew has chosen
//! here: the heading, what it is compared with and the courses of the radios by magnetic north, and the ways
//! over the ground by true north. Only what is shown is turned, and what the crew enters as it is shown.
//!
//! A direction whose other north is not known is not shown. Basis: assumed.

use avionics_base::earth::{LatLon, wrap_360};
use avionics_base::readings::{Bearing, Degrees, Range, Reading};
use avionics_systems::selected::SelectedHeading;
use serde::{Deserialize, Serialize};

use crate::flight_plan::Variation;
use crate::unit::magnetic;

/// Magnetic north can lie on any side of true north.
const EITHER_SIDE: Option<Range<Degrees>> = Range::new(-180.0, 180.0);

/// The north from which directions are counted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum North {
    /// The one of the compass.
    #[default]
    Magnetic,
    /// The one of the charts.
    True,
}

impl North {
    /// How far this north lies to the east of true north, where magnetic north lies `magnetic` of it.
    pub(crate) fn east(self, magnetic: Reading<Degrees>) -> Reading<Degrees> {
        match (self, EITHER_SIDE) {
            (Self::Magnetic, _) => magnetic,
            (Self::True, Some(range)) => Reading::measured(0.0, range),
            (Self::True, None) => Reading::no_data(),
        }
    }

    /// The same at every place on the earth.
    pub(crate) fn everywhere(self, magnetic: Variation) -> Variation {
        const NOWHERE_OFF: fn(LatLon) -> Option<f64> = |_| Some(0.0);
        match self {
            Self::Magnetic => magnetic,
            Self::True => Variation(NOWHERE_OFF),
        }
    }

    /// A direction from magnetic north, which lies `east` of true north, as one from this north. None: nobody
    /// knows how far that is.
    pub(crate) fn turned(self, degrees: f64, east: Option<Degrees>) -> Option<f64> {
        match self {
            Self::Magnetic => Some(degrees),
            Self::True => Some(wrap_360(degrees + east?.0)),
        }
    }

    /// The same for one that is measured.
    pub(crate) fn measured(
        self,
        direction: Reading<Bearing>,
        east: Reading<Degrees>,
    ) -> Reading<Bearing> {
        match (self, EITHER_SIDE) {
            (Self::Magnetic, _) => direction,
            // The same turn the other way round.
            (Self::True, Some(range)) => magnetic(direction, east.map(range, |east| -east.0)),
            (Self::True, None) => Reading::no_data(),
        }
    }

    /// The same for one in whole degrees from 1 to 360.
    pub(crate) fn whole(self, degrees: u16, east: Option<Degrees>) -> Option<u16> {
        if self == Self::Magnetic {
            return Some(degrees);
        }
        let turned = self.turned(degrees.into(), east)?;
        SelectedHeading::next_to(Bearing(turned)).map(SelectedHeading::degrees)
    }
}

#[cfg(test)]
mod tests;
