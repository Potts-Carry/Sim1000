// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! How a place on the earth is written.

use avionics_base::earth::LatLon;
use sim_glass::{Canvas, Point, Text, pt};
use sim1000_avionics::setup::PositionFormat;

/// Draws the latitude and the longitude with the middle of their left ends at `ends`, and lines where no
/// place is known. As in 02177-03b#fig-5-33 the two begin and end alike, so that the figures stand one below
/// the other.
pub(crate) fn draw(
    canvas: &mut Canvas<'_>,
    ends: [Point; 2],
    style: Text,
    (at, format): (Option<LatLon>, PositionFormat),
) {
    let (widest, unknown) = match format {
        PositionFormat::Minutes => ("W000\u{b0}00.00'", UNKNOWN),
        PositionFormat::Seconds => ("W000\u{b0}00'00.0\"", UNKNOWN_SECONDS),
    };
    let wide = canvas.width(style, widest);
    let unknown = || unknown.map(|line| line.map(str::to_owned));
    let lines = at.map_or_else(unknown, |at| written(at, format));
    for (end, [side, figures]) in ends.into_iter().zip(&lines) {
        canvas.text(end, style.left(), side);
        canvas.text(pt(end.x + wide, end.y), style.right(), figures);
    }
}

/// The latitude and the longitude in this format, each with the letter of its side apart: `N`, `37°49.32'` and
/// `W`, `097°24.80'`, or `37°49'19.2"` and `097°24'48.0"`.
fn written(at: LatLon, format: PositionFormat) -> [[String; 2]; 2] {
    let one = |[ahead, behind]: [&str; 2], degrees: f64, room: usize| {
        // Rounded as a whole, so that there are never sixty minutes or seconds.
        let split = |of_a_degree: f64| {
            let parts = (degrees.abs() * of_a_degree).round();
            let whole = (parts / of_a_degree).floor();
            (whole, parts - whole * of_a_degree)
        };
        let side = if degrees < 0.0 { behind } else { ahead };
        let figures = match format {
            PositionFormat::Minutes => {
                let (whole, hundredths) = split(6_000.0);
                format!("{whole:0room$.0}\u{b0}{:05.2}'", hundredths / 100.0)
            }
            PositionFormat::Seconds => {
                let (whole, tenths) = split(36_000.0);
                let minutes = (tenths / 600.0).floor();
                let seconds = (tenths - minutes * 600.0) / 10.0;
                format!("{whole:0room$.0}\u{b0}{minutes:02.0}'{seconds:04.1}\"")
            }
        };
        [side.to_owned(), figures]
    };
    [
        one(["N", "S"], at.lat_deg, 2),
        one(["E", "W"], at.lon_deg, 3),
    ]
}

/// What stands there when no place is known.
const UNKNOWN: [[&str; 2]; 2] = [["_", "__\u{b0}__.__'"], ["_", "___\u{b0}__.__'"]];
const UNKNOWN_SECONDS: [[&str; 2]; 2] = [["_", "__\u{b0}__'__._\""], ["_", "___\u{b0}__'__._\""]];

#[cfg(test)]
mod tests;
