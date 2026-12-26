// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The marks on the scales of the flight instruments: figures, ticks, and how much is in view.
//!
//! The coloured ranges of the airspeed belong to an aircraft and are in [`crate::airspeed_ranges`].

use avionics_scales::scales::{Marks, ScalesError, read};

/// A scale in its unit, in the order of the table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Scale {
    /// Indicated airspeed in knots.
    Airspeed,
    /// Barometric altitude in feet.
    AltitudeFeet,
    /// Barometric altitude in meters.
    AltitudeMeters,
    /// Vertical speed in feet a minute.
    VerticalSpeedFeet,
    /// Vertical speed in meters a second.
    VerticalSpeedMeters,
    /// Pitch in degrees, nose up above zero.
    Pitch,
    /// Bank in degrees, to the right above zero.
    Roll,
    /// Heading in degrees.
    Compass,
    /// The change of heading in six seconds, in degrees, to the right above zero.
    Turn,
}

impl Scale {
    fn read(name: &str, unit: &str) -> Option<Self> {
        match (name, unit) {
            ("airspeed", "kt") => Some(Self::Airspeed),
            ("altitude", "ft") => Some(Self::AltitudeFeet),
            ("altitude", "m") => Some(Self::AltitudeMeters),
            ("vertical speed", "ft/min") => Some(Self::VerticalSpeedFeet),
            ("vertical speed", "m/s") => Some(Self::VerticalSpeedMeters),
            ("pitch", "deg") => Some(Self::Pitch),
            ("roll", "deg") => Some(Self::Roll),
            ("compass", "deg") => Some(Self::Compass),
            ("turn", "deg") => Some(Self::Turn),
            _ => None,
        }
    }
}

/// The marks of every scale, scale after scale.
pub fn scales()
-> Result<impl Iterator<Item = Result<Marks<'static, Scale>, ScalesError>>, ScalesError> {
    read(include_str!("../data/scales.tsv"), Scale::read)
}
