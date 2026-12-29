// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The altimeter that shows heights above a field: `BARO QFE`.
//!
//! The crew sets it to the pressure at the reference point of the field. By that setting the altitude that is
//! shown is the height above that point already, and nothing here changes it. What the crew sets on the page
//! says how high above the sea that point lies, which goes to those who need the altitude above the sea.
//!
//! Every altitude in this program goes by one of three measures:
//!
//! - As it is shown, also as a height above a field: the altitude on the tape in both units, the selected
//!   altitude with its alerter, and the minimum altitude. The crew reads all of them from one tape, so none is
//!   converted, which is assumed. What cold air adds to a minimum altitude goes by where that lies above the sea.
//! - Above the sea: the altitude at which a leg of the plan ends, whether or not the flight display has power, the
//!   transition altitude, which is assumed, and the elevation of a waypoint.
//! - By the standard pressure: the transition level, what is warmer than the standard atmosphere, and the true
//!   airspeed.
//!
//! A simulator is told none of them. A field above some 3,800 feet has a pressure to which the knob does not reach.

use avionics_base::readings::AltimeterSetting;

/// No field lies lower or higher than so many feet.
const FIELDS_FT: core::ops::RangeInclusive<f64> = -2_000.0..=20_000.0;

/// An elevation to the nearest foot. None for one that no field has.
pub(crate) fn elevation(feet: f64) -> Option<i16> {
    let nearest = if feet < 0.0 { feet - 0.5 } else { feet + 0.5 };
    FIELDS_FT.contains(&feet).then_some(nearest as i16)
}

/// From where the elevation comes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum QfeReference {
    /// The crew enters it.
    #[default]
    Manual,
    /// The airport where the plan begins, or its runway there.
    Origin,
    /// That where it ends.
    Destination,
}

/// How the flight display says that heights are shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum QfeMode {
    /// They will be as soon as the setting is another one than the standard pressure.
    Armed,
    /// They are.
    Active,
}

/// What the crew has set. It belongs to the altimeter setting and stays as long as that: a loss of all power takes
/// both, and a new flight, a setup that a deck is handed and the defaults of the page leave both. Basis: assumed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Qfe {
    /// From where the elevation comes.
    pub reference: QfeReference,
    /// How high the reference point lies above the sea, in feet, once that is entered or taken from the plan. It
    /// does not follow the plan later.
    pub elevation_ft: Option<i16>,
    /// Whether the crew has switched it on.
    pub is_on: bool,
}

impl Qfe {
    /// Nothing is set.
    pub(crate) const NONE: Self = Self {
        reference: QfeReference::Manual,
        elevation_ft: None,
        is_on: false,
    };

    /// What there is with this altimeter setting. Without an elevation there is nothing.
    #[must_use]
    pub fn mode(&self, setting: AltimeterSetting) -> Option<QfeMode> {
        let is_on = self.is_on && self.elevation_ft.is_some();
        is_on.then_some(match setting {
            AltimeterSetting::Standard => QfeMode::Armed,
            AltimeterSetting::InchesOfMercury { .. } | AltimeterSetting::Hectopascals { .. } => {
                QfeMode::Active
            }
        })
    }

    /// How high above the sea the altimeter shows zero with this setting, in feet.
    pub(crate) fn zero_ft(&self, setting: AltimeterSetting) -> i16 {
        match self.mode(setting) {
            Some(QfeMode::Active) => self.elevation_ft.unwrap_or_default(),
            Some(QfeMode::Armed) | None => 0,
        }
    }

    /// Takes this elevation. Without one it cannot stay on.
    pub(crate) fn refer(&mut self, reference: QfeReference, elevation_ft: Option<i16>) {
        *self = Self {
            reference,
            elevation_ft,
            is_on: self.is_on && elevation_ft.is_some(),
        };
    }

    /// Hears that the altimeter was set. Going over to the standard pressure switches it off:
    /// 02177-03b#s2-1-setting-baro-qfe-while-on-the-ground.
    pub(crate) fn hear(&mut self, before: AltimeterSetting, now: AltimeterSetting) {
        let goes_over = before != now && now == AltimeterSetting::Standard;
        self.is_on &= !goes_over;
    }
}

#[cfg(test)]
mod tests;
