// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! How a place on the earth is written.

use avionics_base::earth::LatLon;
use sim_glass::{Canvas, Point, Rect, Text, pt};
use sim1000_avionics::setup::PositionFormat;
use sim1000_avionics::setup_page::NumberEntry;

use crate::colours::{BLACK, CYAN};
use crate::entry;

/// Draws the latitude and the longitude with the middle of their left ends at `ends`, and lines where no
/// place is known. As in 02177-03b#fig-5-33 the two begin and end alike, so that the figures stand one below
/// the other.
pub(crate) fn draw(
    canvas: &mut Canvas<'_>,
    ends: [Point; 2],
    style: Text,
    (at, format): (Option<LatLon>, PositionFormat),
) {
    let wide = width(canvas, style, format);
    let unknown = match format {
        PositionFormat::Minutes => UNKNOWN,
        PositionFormat::Seconds => UNKNOWN_SECONDS,
    };
    let unknown = || unknown.map(|line| line.map(str::to_owned));
    let lines = at.map_or_else(unknown, |at| written(at, format));
    for (end, line) in ends.into_iter().zip(&lines) {
        draw_written(canvas, end, style, (line, wide));
    }
}

fn draw_written(
    canvas: &mut Canvas<'_>,
    end: Point,
    style: Text,
    ([side, figures], wide): (&[String; 2], f32),
) {
    canvas.text(end, style.left(), side);
    canvas.text(pt(end.x + wide, end.y), style.right(), figures);
}

/// Draws the latitude alone, or the longitude, as a field of this height: dark on cyan where it `is_lit`.
pub(crate) fn draw_field(
    canvas: &mut Canvas<'_>,
    end: Point,
    (style, high): (Text, f32),
    (at, format): (LatLon, PositionFormat),
    (is_longitude, is_lit): (bool, bool),
) {
    let [latitude, longitude] = written(at, format);
    let line = if is_longitude { longitude } else { latitude };
    let wide = width(canvas, style, format);
    if is_lit {
        let ground = Rect::new(end.x - 2.0, end.y - high / 2.0, wide + 4.0, high);
        canvas.fill(ground, CYAN);
    }
    let style = style.coloured(if is_lit { BLACK } else { CYAN });
    draw_written(canvas, end, style, (&line, wide));
}

/// How wide both are.
pub(crate) fn width(canvas: &mut Canvas<'_>, style: Text, format: PositionFormat) -> f32 {
    let widest = match format {
        PositionFormat::Minutes => "W000\u{b0}00.00'",
        PositionFormat::Seconds => "W000\u{b0}00'00.0\"",
    };
    canvas.width(style, widest)
}

/// Draws one of them while it is entered, `sides` being the letters of its two sides. What stands at the cursor is dark
/// on cyan, unless the cursor `is_dark`.
pub(crate) fn draw_entry(
    canvas: &mut Canvas<'_>,
    end: Point,
    (style, high): (Text, f32),
    (entry, is_dark): (&NumberEntry, bool),
    (sides, format): ([char; 2], PositionFormat),
) {
    let mut letters = entry::letters(entry, is_dark);
    let (sign, is_lit) = letters.remove(0);
    let [ahead, behind] = sides;
    let side = if sign == '-' { behind } else { ahead };
    let left = canvas.width(style, &side.to_string());
    entry::draw_letters(
        canvas,
        [end.x + left, end.y],
        (style, high),
        vec![(side, is_lit)],
    );
    // What stands before so many of the last figures and is not entered.
    let signs: &[(char, usize)] = match format {
        PositionFormat::Minutes => &[('\'', 0), ('.', 2), ('\u{b0}', 4)],
        PositionFormat::Seconds => &[('"', 0), ('.', 1), ('\'', 3), ('\u{b0}', 5)],
    };
    let figures = letters.len();
    for (sign, before) in signs.iter().rev() {
        // From the left, each behind those that stand there already.
        let there = letters.len() - figures;
        letters.insert(figures - before + there, (*sign, false));
    }
    let wide = width(canvas, style, format);
    entry::draw_letters(canvas, [end.x + wide, end.y], (style, high), letters);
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
