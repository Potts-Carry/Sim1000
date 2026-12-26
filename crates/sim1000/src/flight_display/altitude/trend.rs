// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The trend of the altitude: a line along the tape from the pointer to where the aircraft will be soon.

use avionics_base::readings::{FeetPerMinute, Reading};
use sim_glass::{Canvas, Rect};

use super::FIELD;
use crate::colours::{MAGENTA, WHITE};

/// The line reaches as far as the aircraft climbs in six seconds.
const MINUTES: f64 = 6.0 / 60.0;
/// The slowest climb that has a line, the smallest one that the vertical speed has in figures. Basis: assumed.
const LEAST_FPM: f64 = 50.0;
/// The width of the line and that of its edge.
const WIDTH: f32 = 5.3;
const EDGE: f32 = 1.0;

/// How many feet the aircraft will be higher. None when the altitude stays, or nobody knows.
pub(super) fn climb(speed: Reading<FeetPerMinute>) -> Option<f64> {
    let speed = speed.valid()?.0;
    (speed.abs() >= LEAST_FPM).then_some(speed * MINUTES)
}

/// Draws the line between two heights on the tape.
pub(super) fn draw(canvas: &mut Canvas<'_>, from: f32, to: f32) {
    let line = Rect::new(FIELD.x, from.min(to), WIDTH, (from - to).abs());
    canvas.fill(line, MAGENTA);
    canvas.frame(line, EDGE, WHITE);
}

#[cfg(test)]
mod tests;
