// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! An altitude near an airport, corrected for air that is colder there than the standard atmosphere.
//!
//! An altimeter reckons with that atmosphere. Cold air is denser, and in it an altimeter shows more than
//! the aircraft has.

use avionics_base::memory::Ident;
use avionics_base::navdata::NavPoint;

/// The crew can enter a temperature down to so many degrees Celsius below zero and up to so many above.
const LIMIT_C: i8 = 59;
/// The standard atmosphere, ICAO Doc 7488: the temperature at the sea in degrees Celsius, by how much it is
/// less with each foot, and the freezing point of water in kelvin.
const SEA_C: f64 = 15.0;
const LAPSE_C_FT: f64 = 0.001_981_2;
const FREEZING_K: f64 = 273.15;
/// No airport lies lower or higher than so many feet. A database that says so of one is wrong.
const LAND_FT: core::ops::RangeInclusive<f64> = -2_000.0..=20_000.0;

/// The air at the airport where the flight ends, as far as it is known.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DestinationAir {
    /// The airport.
    pub airport: Ident,
    /// How high that lies, in feet.
    pub elevation_ft: Option<f64>,
    /// The temperature there in degrees Celsius, once the crew has entered it.
    pub celsius: Option<i8>,
}

impl DestinationAir {
    /// The altitude to be flown in this air where `feet` are prescribed, to the nearest foot. None as long as
    /// something is not known. Air that is no colder than the standard atmosphere changes nothing, and
    /// nothing is lowered. Basis of that: assumed.
    ///
    /// The guide has no law, but five altitudes and what becomes of them: 02177-03b#fig-2-51, #fig-5-77,
    /// #fig-5-78 and #fig-5-79. This law is derived from them. It gives all five when one of the two airports
    /// lies between 6187.1 and 6190.3 feet and the other between 655.2 and 660.7.
    #[must_use]
    pub fn compensated(&self, feet: u16) -> Option<u16> {
        self.compensated_above(feet, 0)
    }

    /// The same for `feet` that are counted from a point so high above the sea.
    pub(crate) fn compensated_above(&self, feet: u16, zero_ft: i16) -> Option<u16> {
        let elevation_ft = self.elevation_ft.filter(|feet| LAND_FT.contains(feet))?;
        let celsius = f64::from(self.celsius?);
        let colder = SEA_C - LAPSE_C_FT * elevation_ft - celsius;
        let above = f64::from(feet) + f64::from(zero_ft) - elevation_ft;
        // The mean temperature between the airport and the altitude, and how the two atmospheres differ.
        let mean_k = FREEZING_K + celsius - LAPSE_C_FT * above / 2.0;
        let more = above.max(0.0) * colder.max(0.0) / mean_k;
        Some((f64::from(feet) + more + 0.5) as u16)
    }
}

/// How high above the sea an aircraft really is, feet, whose altimeter shows `altitude_ft` over a ground at `ground_ft`
/// and which flies in air of this temperature. The air under it is taken to differ from the standard atmosphere by as
/// much as that around it. Derived from ICAO Doc 7488: a layer of air is as much thicker as it is warmer.
pub(crate) fn true_altitude_ft(altitude_ft: f64, celsius: f64, ground_ft: f64) -> f64 {
    let warmer = celsius - (SEA_C - LAPSE_C_FT * altitude_ft);
    let mean_k = FREEZING_K + SEA_C - LAPSE_C_FT * f64::midpoint(altitude_ft, ground_ft);
    ground_ft + (altitude_ft - ground_ft) * (mean_k + warmer) / mean_k
}

/// The temperature that the crew has entered, and for which airport. All that is corrected goes by this one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct EnteredTemperature(Option<(Ident, i8)>);

impl EnteredTemperature {
    /// Nothing is entered.
    pub(crate) const NONE: Self = Self(None);

    /// The air at `airport`. What was entered for another one does not count there. Basis: assumed.
    pub(crate) fn at(&self, airport: &NavPoint) -> DestinationAir {
        let here = self.0.filter(|(ident, _)| *ident == airport.ident);
        DestinationAir {
            airport: airport.ident,
            elevation_ft: airport.elevation_ft,
            celsius: here.map(|(_, celsius)| celsius),
        }
    }

    /// Makes it so many degrees warmer at `airport`. The first click counts from zero. Basis of that:
    /// assumed.
    pub(crate) fn turn(&mut self, clicks: i8, airport: &NavPoint) {
        if clicks != 0 {
            let celsius = self.at(airport).celsius.unwrap_or_default();
            let to = celsius.saturating_add(clicks).clamp(-LIMIT_C, LIMIT_C);
            self.0 = Some((airport.ident, to));
        }
    }
}

#[cfg(test)]
mod tests;
