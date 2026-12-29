// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The vertical speed that leads down to the altitude of the plan.
//!
//! Its place and its size are derived: measured in 02177-03b#fig-7-15 and #fig-7-16, which have the original
//! size, to about half a unit.

use sim_glass::{Canvas, pt};

use super::LEFT;
use crate::colours::{BLACK, MAGENTA};

/// The mark comes out from under the altimeter without its tip. Its two ends across,
const ACROSS: [f32; 2] = [LEFT + 0.5, 818.0];
/// and how far from the middle an arm lies there, at its outer and its inner side.
const AT_THE_LEFT: [f32; 2] = [5.0, 1.5];
const AT_THE_RIGHT: [f32; 2] = [9.8, 6.2];

/// Draws it at the height `y`, over the pointer.
pub(super) fn draw(canvas: &mut Canvas<'_>, y: f32) {
    let [left, right] = ACROSS;
    let ([far, near], [outer, inner]) = (AT_THE_LEFT, AT_THE_RIGHT);
    for side in [-1.0, 1.0] {
        let arm = [
            pt(left, y + side * far),
            pt(right, y + side * outer),
            pt(right, y + side * inner),
            pt(left, y + side * near),
        ];
        canvas.path(&arm, 2.0, BLACK);
        canvas.polygon(&arm, MAGENTA);
    }
}

#[cfg(test)]
mod tests;
