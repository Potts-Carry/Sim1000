// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! How a place on the earth is written.

use avionics_base::earth::LatLon;

/// The latitude and the longitude in degrees, minutes and hundredths of a minute, as in
/// 02177-03b#fig-5-33: `N 37°49.32'` and `W097°24.80'`.
pub(crate) fn written(at: LatLon) -> [String; 2] {
    let one = |[ahead, behind]: [&str; 2], degrees: f64, room: usize| {
        // Rounded as a whole, so that there are never sixty minutes.
        let hundredths = (degrees.abs() * 6_000.0).round();
        let whole = (hundredths / 6_000.0).floor();
        let minutes = (hundredths - whole * 6_000.0) / 100.0;
        let side = if degrees < 0.0 { behind } else { ahead };
        let gap = if room == 2 { " " } else { "" };
        format!("{side}{gap}{whole:0room$.0}\u{b0}{minutes:05.2}'")
    };
    [
        one(["N", "S"], at.lat_deg, 2),
        one(["E", "W"], at.lon_deg, 3),
    ]
}

/// What stands there when no place is known.
pub(crate) const UNKNOWN: [&str; 2] = ["_ __\u{b0}__.__'", "____\u{b0}__.__'"];

#[cfg(test)]
mod tests;
