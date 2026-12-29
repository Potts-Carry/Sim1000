// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The vertical speed that the autopilot keeps: its box above the scale, and its bug on that.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-7-8, which has the original size, to about half a unit.

use sim_glass::{Canvas, FaceId, Rect, Text};

use super::super::bug::Bug;
use super::LEFT;
use crate::colours::{CYAN, SIGN};

const PLACE: Rect = Rect::new(LEFT, 109.0, 68.5, 21.0);
const FIGURES: Text = Text::new(FaceId::Regular, 14.5, CYAN).in_cells(11.5);
/// The tip of the pointer fits into its notch.
const ON_SCALE: Bug = Bug {
    back: 810.1,
    open: 817.1,
    tip: 811.0,
    half: 8.5,
    notch: 4.5,
};

/// Draws the box with these figures.
pub(super) fn boxed(canvas: &mut Canvas<'_>, figures: &str) {
    canvas.rounded(PLACE, 4.0, Some(SIGN), None);
    canvas.text(PLACE.centre(), FIGURES, figures);
}

/// Draws the bug with its middle at `y`.
pub(super) fn bug(canvas: &mut Canvas<'_>, y: f32) {
    ON_SCALE.draw(canvas, y, CYAN);
}

#[cfg(test)]
mod tests;
