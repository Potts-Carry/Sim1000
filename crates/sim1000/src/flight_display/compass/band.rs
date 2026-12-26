// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The band at the foot of the flight display, above the softkeys. The compass stands before it, and through
//! its card the ground is seen and not the band.
//!
//! Places and the colour are derived: measured in 02177-03b#fig-4-1 and #fig-5-83, to about half a unit.

use sim_glass::{Canvas, Point, pt};

use super::{CENTRE, RADIUS};
use crate::colours::BAR_TOP;

/// The upper and the lower edge of the band, and the right edge of the screen.
const TOP: f32 = 682.5;
const FOOT: f32 = 739.0;
const RIGHT: f32 = 1_024.0;
/// So many straight pieces follow the edge of the card on each side.
const PIECES: u8 = 24;

/// Draws the band at both sides of the card and below it.
///
/// Each side is laid down in convex pieces that all reach to the foot, so that no seam is seen between them.
pub(super) fn draw(canvas: &mut Canvas<'_>) {
    let edge = |piece: u8| {
        let y = TOP + (CENTRE.y + RADIUS - TOP) * f32::from(piece) / f32::from(PIECES);
        let half = (RADIUS * RADIUS - (y - CENTRE.y) * (y - CENTRE.y)).max(0.0);
        (half.sqrt(), y)
    };
    for piece in 0..PIECES {
        let (upper, lower) = (edge(piece), edge(piece.saturating_add(1)));
        for (side, border) in [(-1.0, 0.0), (1.0, RIGHT)] {
            let at = |(half, y): (f32, f32)| pt(CENTRE.x + side * half, y);
            let [one, two]: [Point; 2] = [at(upper), at(lower)];
            let corners = [
                pt(border, one.y),
                one,
                two,
                pt(two.x, FOOT),
                pt(border, FOOT),
            ];
            canvas.polygon(&corners, BAR_TOP);
        }
    }
}

#[cfg(test)]
mod tests;
