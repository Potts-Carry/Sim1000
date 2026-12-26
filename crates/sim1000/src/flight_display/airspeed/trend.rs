// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The trend of the airspeed: a line beside the tape from the tip of the pointer to the speed of soon.
//!
//! Its place and size are derived: measured in 02177-03b#fig-2-5, to about half a unit.

use sim_glass::{Canvas, Rect};

use super::FIELD;
use crate::colours::{MAGENTA, WHITE};

/// What lies between the line and the tape, the width of the line and that of its edge.
const APART: f32 = 0.5;
const WIDTH: f32 = 5.3;
const EDGE: f32 = 1.0;

/// Draws the line between two heights beside the tape.
pub(super) fn draw(canvas: &mut Canvas<'_>, from: f32, to: f32) {
    let line = Rect::new(
        FIELD.right() + APART,
        from.min(to),
        WIDTH,
        (from - to).abs(),
    );
    canvas.fill(line, MAGENTA);
    canvas.frame(line, EDGE, WHITE);
}

#[cfg(test)]
mod tests;
