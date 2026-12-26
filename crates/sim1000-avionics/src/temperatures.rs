// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The temperature of the air outside, and how much warmer it is than the standard atmosphere.

use avionics_base::laws;
use avionics_base::readings::{AirData, Celsius, Range, Reading};

/// How far from the standard the air can be. Wide, so that no true value is taken for a wrong one.
const DIFFERENCE_C: Option<Range<Celsius>> = Range::new(-150.0, 150.0);

/// The two temperatures at the foot of the display.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Temperatures {
    /// That of the air outside.
    pub outside: Reading<Celsius>,
    /// How much warmer that is than the standard atmosphere at the pressure altitude.
    pub above_standard: Reading<Celsius>,
}

impl Temperatures {
    pub(crate) fn of(air: &AirData) -> Self {
        Self {
            outside: air.outside_temperature,
            above_standard: above_standard(air),
        }
    }
}

fn above_standard(air: &AirData) -> Reading<Celsius> {
    let Some(range) = DIFFERENCE_C else {
        return Reading::no_data();
    };
    let Some(pressure) = air.pressure_altitude.valid() else {
        // It is missing for the reason for which the altitude is.
        return air.pressure_altitude.map(range, |_| f64::NAN);
    };
    air.outside_temperature.map(range, |outside| {
        laws::above_standard(pressure, outside).map_or(f64::NAN, |above| above.0)
    })
}

#[cfg(test)]
mod tests;
