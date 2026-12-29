// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The altimeter setting, of which there is one for both displays.
//!
//! It belongs to the deck, as what the transponder was asked for does. The flight display is lent it for
//! each step and gives it back with what the crew has done there.

use avionics_base::readings::{AltimeterSetting, PressureUnit};

use crate::setup::Qfe;
use crate::unit::Act;

/// What the altimeter is set to, as it was set. What a display shows of it is rounded to the unit that is
/// chosen there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Altimeter(AltimeterSetting);

impl Default for Altimeter {
    /// 29.92 inches, in figures and not by the name of the standard atmosphere. Basis: assumed.
    fn default() -> Self {
        Self(AltimeterSetting::Standard.turned(0, PressureUnit::Inches))
    }
}

impl Altimeter {
    /// The setting as it was made.
    pub(crate) const fn setting(self) -> AltimeterSetting {
        self.0
    }

    /// Does `act`, of which each click is a step of `unit`. What is no setting of it changes nothing. `qfe` hears of
    /// every setting, whoever makes it.
    pub(crate) fn work(&mut self, act: Act, unit: PressureUnit, qfe: &mut Qfe) {
        let before = self.0;
        self.0 = match act {
            Act::AltimeterSetting(clicks) => self.0.turned(clicks, unit),
            // No click in its own unit: that brings it within the reach of the knob and rounds nothing.
            Act::SelectAltimeter(setting) => match setting {
                AltimeterSetting::Standard => setting,
                AltimeterSetting::InchesOfMercury { .. } => setting.turned(0, PressureUnit::Inches),
                AltimeterSetting::Hectopascals { .. } => {
                    setting.turned(0, PressureUnit::Hectopascals)
                }
            },
            _ => self.0,
        };
        qfe.hear(before, self.0);
    }
}
