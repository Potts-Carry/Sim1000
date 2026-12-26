// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The short lines that stand on the foot of a line of letters for figures that are missing.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-4-28, to about half a unit.

use sim_glass::{Canvas, Point, Rect, Rgba8};

/// From one line to the next, and how long, how high and how far below the middle of the letters they are.
const PITCH: f32 = 11.0;
const LONG: f32 = 9.0;
const HIGH: f32 = 1.0;
const LOW: f32 = 5.5;

/// Draws `count` lines beside letters with their middle at the height of `end`, where the last line ends.
pub(super) fn draw(canvas: &mut Canvas<'_>, end: Point, count: u8, colour: Rgba8) {
    for before in 0..count {
        let left = end.x - LONG - PITCH * f32::from(before);
        canvas.fill(Rect::new(left, end.y + LOW, LONG, HIGH), colour);
    }
}
