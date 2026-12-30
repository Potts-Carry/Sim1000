// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The path down of the plan on the scale at the left of the tape.
//!
//! Its place and its size are derived: measured in 02177-03b#fig-7-15, which has the original size, to about
//! half a unit.

use sim_glass::{Canvas, pt};

use super::glideslope;
use crate::colours::{BLACK, MAGENTA};

/// The tip of the mark, its right end, and where its two arms part.
const TIP: f32 = 678.2;
const END: f32 = 695.9;
const FORK: f32 = 683.2;
/// How far from the middle an arm ends, at its outer and its inner side.
const ARM: [f32; 2] = [11.7, 7.5];

/// Draws the scale with the path, which lies so far `above` the aircraft; the second dot is one.
pub(super) fn draw(canvas: &mut Canvas<'_>, above: f64) {
    glideslope::scale(canvas, "V", MAGENTA);
    let y = glideslope::height(above);
    let [outer, inner] = ARM;
    let arms = [-1.0, 1.0].map(|side| {
        [
            pt(TIP, y),
            pt(END, y + side * outer),
            pt(END, y + side * inner),
            pt(FORK, y),
        ]
    });
    for arm in &arms {
        canvas.outline(arm, 2.0, BLACK);
    }
    for arm in &arms {
        canvas.polygon(arm, MAGENTA);
    }
}

#[cfg(test)]
mod tests;
