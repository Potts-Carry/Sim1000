// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The edge of a box, which runs from a light blue at its top to a dark grey at its foot.
//!
//! Derived: both ends were measured in pictures of the screen that were never printed. Between them the run is even,
//! in a high box as in a low one: 02177-03b#fig-5-41.

use std::f32::consts::{FRAC_PI_2, PI};

use sim_glass::{Canvas, Rect, Rgba8, Theme, pt};

const TOP: Rgba8 = Rgba8::rgb(144, 176, 201);
const FOOT: Rgba8 = Rgba8::rgb(95, 95, 95);

/// Into how many pieces of one colour the straight part of each side goes. The colours of two that meet are three steps
/// of 255 apart, which nobody sees.
const PIECES: usize = 24;

/// Draws the edge of `whole`, so wide, round corners of this radius.
pub(crate) fn draw(canvas: &mut Canvas<'_>, whole: Rect, radius: f32, width: f32) {
    let [left, right] = [whole.x, whole.x + whole.w];
    let [top, foot] = [whole.y, whole.y + whole.h];
    let radius = radius.min(whole.w / 2.0).min(whole.h / 2.0);
    let [upper, lower] = [top + radius, foot - radius];
    let [inner_left, inner_right] = [left + radius, right - radius];
    let colour = |y: f32| Theme::mix(TOP, FOOT, (y - top) / whole.h);
    for (y, middle, starts) in [
        (top, upper, [-FRAC_PI_2, 0.0]),
        (foot, lower, [PI, FRAC_PI_2]),
    ] {
        canvas.line(pt(inner_left, y), pt(inner_right, y), width, colour(y));
        for (x, start) in [inner_left, inner_right].into_iter().zip(starts) {
            // Most of a corner is as near to the side as to the end of the box.
            let colour = colour((y + middle) / 2.0);
            canvas.arc(pt(x, middle), radius, [start, FRAC_PI_2], width, colour);
        }
    }
    let piece = (lower - upper) / PIECES as f32;
    for place in 0..PIECES {
        let from = upper + piece * place as f32;
        for x in [left, right] {
            canvas.line(
                pt(x, from),
                pt(x, from + piece),
                width,
                colour(from + piece / 2.0),
            );
        }
    }
}

#[cfg(test)]
pub(crate) mod tests;
