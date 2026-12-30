// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The bars at the top of the screen, which hang from its edge.
//!
//! Its edges are derived: measured in 02177-03b#fig-4-1 and #fig-5-83, which have the original
//! size, to about half a unit.

use sim_glass::{Canvas, Point, Rect, Rgba8, Text};

use crate::colours::{BAR_EDGE, BAR_LOW, BAR_TOP};

/// How far the bars reach down.
pub(super) const FOOT: f32 = 55.5;
/// Where the two lines of text stand in the boxes of the radios.
pub(super) const ROWS: [f32; 2] = [15.8, 40.2];
/// The radius of the lower corners, and how far the ground is shaded above them.
const ROUND: f32 = 10.0;
const SHADED: f32 = 45.0;
/// How far a corner that is not seen lies beyond the edge of the screen.
const BEYOND: f32 = 2.0 * ROUND;

/// Draws the ground of the bar from `left` to `right`. A side at the edge of the screen has no corner.
pub(super) fn ground(canvas: &mut Canvas<'_>, [left, right]: [f32; 2], screen: Rect) {
    let seen = Rect::new(left, 0.0, right - left, FOOT + 1.0);
    canvas.clipped(seen, |canvas| {
        let from = if left > screen.x { left } else { left - BEYOND };
        let to = if right < screen.right() {
            right
        } else {
            right + BEYOND
        };
        let whole = Rect::new(from, -BEYOND, to - from, FOOT + BEYOND);
        canvas.rounded(whole, ROUND, Some(BAR_LOW), None);
        canvas.shade(Rect::new(left, 0.0, right - left, SHADED), BAR_TOP, BAR_LOW);
        canvas.rounded(whole, ROUND, None, Some((1.0, BAR_EDGE)));
    });
}

/// Draws the sign of the direct-to behind a word, from `foot`: an arrow of this length with the letter so far within it.
pub(super) fn direct_sign(
    canvas: &mut Canvas<'_>,
    foot: Point,
    [length, inside]: [f32; 2],
    letters: Text,
) {
    canvas.text(sim_glass::pt(foot.x + inside, foot.y), letters.left(), "D");
    arrow(canvas, foot, length, letters.colour);
}

/// Draws an arrow of this length to the right, which begins at `foot`.
pub(super) fn arrow(canvas: &mut Canvas<'_>, foot: Point, length: f32, colour: Rgba8) {
    let head = foot.x + length - 8.0;
    let corner = |x, y| sim_glass::pt(x, foot.y + y);
    let corners = [
        corner(foot.x, -1.8),
        corner(head, -1.8),
        corner(head, -5.5),
        corner(foot.x + length, 0.0),
        corner(head, 5.5),
        corner(head, 1.8),
        corner(foot.x, 1.8),
    ];
    canvas.polygon(&corners, colour);
}
