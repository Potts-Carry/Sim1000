// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The fields in which the crew sets something, and what the small ring does in each.

use crate::setup::{PositionFormat, Setup, TemperatureUnit};

/// Where the cursor can stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Field {
    /// The unit of the temperatures.
    #[default]
    Temperature,
    /// How a position is written.
    Position,
}

/// The fields in the order of the large ring: down each column of boxes, from the left. Basis: assumed.
const FIELDS: [Field; 2] = [Field::Temperature, Field::Position];

const TEMPERATURES: [TemperatureUnit; 2] = [TemperatureUnit::Celsius, TemperatureUnit::Fahrenheit];
const POSITIONS: [PositionFormat; 2] = [PositionFormat::Minutes, PositionFormat::Seconds];

/// So many clicks on from `is` among `all`, and not beyond the first and the last. Basis of the ends: assumed,
/// as on the page with the timers.
fn moved<T: Copy + PartialEq>(all: &[T], is: T, clicks: i8) -> T {
    let place = all.iter().position(|one| *one == is).unwrap_or_default();
    let last = all.len().saturating_sub(1);
    let to = place.saturating_add_signed(isize::from(clicks)).min(last);
    all.get(to).copied().unwrap_or(is)
}

impl Field {
    /// The field so many clicks of the large ring further.
    pub(super) fn after(self, clicks: i8) -> Self {
        moved(&FIELDS, self, clicks)
    }

    /// Chooses in this field what lies so many clicks further.
    pub(super) fn turn(self, setup: &mut Setup, clicks: i8) {
        let units = &mut setup.units;
        match self {
            Self::Temperature => {
                units.temperature = moved(&TEMPERATURES, units.temperature, clicks)
            }
            Self::Position => units.position = moved(&POSITIONS, units.position, clicks),
        }
    }

    /// Sets what stands in this field of `chosen`, and nothing else.
    pub(super) const fn put(self, chosen: &Setup, to: &mut Setup) {
        match self {
            Self::Temperature => to.units.temperature = chosen.units.temperature,
            Self::Position => to.units.position = chosen.units.position,
        }
    }
}
