// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! How a place on the earth is written.

use avionics_base::earth::LatLon;
use sim_glass::{Canvas, Point, Text, pt};

/// The letters of a line as wide as any.
const WIDEST: &str = "W000\u{b0}00.00'";

/// Draws the latitude and the longitude with the middle of their left ends at `ends`, and lines where no
/// place is known. As in 02177-03b#fig-5-33 the two begin and end alike, so that the figures stand one below
/// the other.
pub(crate) fn draw(canvas: &mut Canvas<'_>, ends: [Point; 2], style: Text, at: Option<LatLon>) {
    let wide = canvas.width(style, WIDEST);
    let lines = at.map_or(UNKNOWN.map(|line| line.map(str::to_owned)), written);
    for (end, [side, figures]) in ends.into_iter().zip(&lines) {
        canvas.text(end, style.left(), side);
        canvas.text(pt(end.x + wide, end.y), style.right(), figures);
    }
}

/// The latitude and the longitude in degrees, minutes and hundredths of a minute, each with the letter of its
/// side apart: `N`, `37°49.32'` and `W`, `097°24.80'`.
fn written(at: LatLon) -> [[String; 2]; 2] {
    let one = |[ahead, behind]: [&str; 2], degrees: f64, room: usize| {
        // Rounded as a whole, so that there are never sixty minutes.
        let hundredths = (degrees.abs() * 6_000.0).round();
        let whole = (hundredths / 6_000.0).floor();
        let minutes = (hundredths - whole * 6_000.0) / 100.0;
        let side = if degrees < 0.0 { behind } else { ahead };
        let figures = format!("{whole:0room$.0}\u{b0}{minutes:05.2}'");
        [side.to_owned(), figures]
    };
    [
        one(["N", "S"], at.lat_deg, 2),
        one(["E", "W"], at.lon_deg, 3),
    ]
}

/// What stands there when no place is known.
const UNKNOWN: [[&str; 2]; 2] = [["_", "__\u{b0}__.__'"], ["_", "___\u{b0}__.__'"]];

#[cfg(test)]
mod tests;
