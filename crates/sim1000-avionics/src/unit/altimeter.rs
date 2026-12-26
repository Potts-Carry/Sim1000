// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! How the crew sets the altimeter.

use avionics_base::readings::AltimeterSetting;

use super::{FlightUnit, PressureUnit};

/// What a crew can choose for the altimeter setting, both ends among it, and what it begins with.
/// Basis: assumed; no original says how far the knob goes.
const INCHES: [u16; 2] = [2_600, 3_200];
const HECTOPASCALS: [u16; 2] = [880, 1_084];
pub(super) const STANDARD_INCHES: u16 = 2_992;
const STANDARD_HECTOPASCALS: u16 = 1_013;
/// Hectopascals in a hundredth of an inch of mercury.
const HECTOPASCALS_IN_ONE: f64 = 0.338_639;

impl FlightUnit {
    /// Goes over to another unit, with the setting as near to what it was as that unit has it.
    pub(super) fn choose(&mut self, unit: PressureUnit) {
        self.pressure = unit;
        self.shown.altimeter = match (self.shown.altimeter, unit) {
            (AltimeterSetting::InchesOfMercury { hundredths }, PressureUnit::Hectopascals) => {
                let whole = f64::from(hundredths) * HECTOPASCALS_IN_ONE + 0.5;
                AltimeterSetting::Hectopascals {
                    whole: whole as u16,
                }
            }
            (AltimeterSetting::Hectopascals { whole }, PressureUnit::Inches) => {
                let hundredths = f64::from(whole) / HECTOPASCALS_IN_ONE + 0.5;
                AltimeterSetting::InchesOfMercury {
                    hundredths: hundredths as u16,
                }
            }
            (as_it_was, _) => as_it_was,
        };
    }

    /// Turns the setting. From that of the standard atmosphere it goes on from there. Basis: assumed.
    pub(super) fn turn_setting(&mut self, clicks: i8) {
        let turned = |from: u16, [least, greatest]: [u16; 2]| {
            from.saturating_add_signed(i16::from(clicks))
                .clamp(least, greatest)
        };
        self.shown.altimeter = match (self.shown.altimeter, self.pressure) {
            (AltimeterSetting::InchesOfMercury { hundredths }, _) => {
                AltimeterSetting::InchesOfMercury {
                    hundredths: turned(hundredths, INCHES),
                }
            }
            (AltimeterSetting::Hectopascals { whole }, _) => AltimeterSetting::Hectopascals {
                whole: turned(whole, HECTOPASCALS),
            },
            (AltimeterSetting::Standard, PressureUnit::Inches) => {
                AltimeterSetting::InchesOfMercury {
                    hundredths: turned(STANDARD_INCHES, INCHES),
                }
            }
            (AltimeterSetting::Standard, PressureUnit::Hectopascals) => {
                AltimeterSetting::Hectopascals {
                    whole: turned(STANDARD_HECTOPASCALS, HECTOPASCALS),
                }
            }
        };
    }
}
