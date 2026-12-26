// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The coloured ranges of the airspeed, in a strip at the edge of the tape with the ticks.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-2-5, to about half a unit. There the white
//! of the flaps takes the left part of the strip where the green of normal flight lies beside it. That
//! the stripes begin at the never exceed speed and move with the tape is assumed.

use sim_glass::{Canvas, Rect, Rgba8, pt};
use sim1000_avionics::airspeed_ranges::OF_172S;

use super::{FIELD, LEAST, TAPE};
use crate::colours::{RANGE_AMBER, RANGE_GREEN, RANGE_RED, WHITE};
use crate::flight_display::Scales;

/// The width of the strip, and that of the white beside the green.
const WIDTH: f32 = 9.0;
const BESIDE: f32 = 4.0;
/// From one red stripe to the next. Each is half as high, and rises to the right by as much as it is wide.
const STRIPES: f32 = 18.0;

/// Draws the strip with `now` at the pointer.
pub(super) fn draw(canvas: &mut Canvas<'_>, scales: &Scales, now: f32) {
    let ranges = OF_172S;
    let left = FIELD.right() - WIDTH;
    let at = |speed: f32| TAPE.held(scales, now, speed);
    let mut band = |from: f32, to: f32, x: f32, colour: Rgba8| {
        let (low, high) = (at(from), at(to));
        if high < low {
            canvas.fill(Rect::new(x, high, FIELD.right() - x, low - high), colour);
        }
    };
    band(LEAST as f32, ranges.low_to, left, RANGE_RED);
    band(ranges.low_to, ranges.flaps_to, left, WHITE);
    band(
        ranges.normal_from,
        ranges.flaps_to,
        left + BESIDE,
        RANGE_GREEN,
    );
    band(ranges.flaps_to, ranges.caution_from, left, RANGE_GREEN);
    band(ranges.caution_from, ranges.never_exceed, left, RANGE_AMBER);
    stripes(canvas, TAPE.place(scales, now, ranges.never_exceed));
}

/// Draws the red and white stripes from `foot` up to the end of the tape.
fn stripes(canvas: &mut Canvas<'_>, foot: f32) {
    let low = foot.min(FIELD.bottom());
    if low <= FIELD.y {
        return;
    }
    let part = Rect::new(FIELD.right() - WIDTH, FIELD.y, WIDTH, low - FIELD.y);
    canvas.fill(part, WHITE);
    canvas.clipped(part, |canvas| {
        // The lowest stripe of which something is in view. The next ones stand above it.
        let mut y = low + (foot - low).rem_euclid(STRIPES);
        while y > FIELD.y {
            let corners = [
                pt(part.x, y),
                pt(part.x, y - STRIPES / 2.0),
                pt(part.right(), y - STRIPES / 2.0 - WIDTH),
                pt(part.right(), y - WIDTH),
            ];
            canvas.polygon(&corners, RANGE_RED);
            y -= STRIPES;
        }
    });
}

#[cfg(test)]
mod tests;
