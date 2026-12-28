// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The sign at the right of the compass that the position from the satellites is lost, or there again.
//!
//! Sizes and colours are derived: measured in 02177-03b#fig-2-52, which has the original size, and the place
//! in 02177-03b#tab-1-1, to about half a unit. That the second one begins at the same edge as the first and
//! has its middle at the same height is assumed: it is printed without the compass.

use sim_glass::{Canvas, FaceId, Point, Rect, Text, pt};
use sim1000_avionics::integrity::Integrity;

use super::CENTRE;
use crate::colours::{AMBER, BLACK, INTEGRITY, WHITE};

const LEFT: f32 = CENTRE.x + 153.0;
const MIDDLE: f32 = CENTRE.y - 73.5;
const LOST: Rect = Rect::new(LEFT, MIDDLE - 11.5, 84.0, 23.0);
const RESTORED: Rect = Rect::new(LEFT, MIDDLE - 21.5, 101.0, 43.0);
const WORDS: Text = Text::new(FaceId::Regular, 13.8, BLACK);
/// How far each of the two lines of the second one is from its middle.
const LINE: f32 = 10.0;

/// Draws the sign, if there is one. It is there whatever the navigation goes by, and at an unusual attitude
/// too. Basis: assumed; the guide names it neither with a source nor among what goes at such an attitude.
pub(super) fn draw(canvas: &mut Canvas<'_>, integrity: Integrity) {
    match integrity {
        Integrity::Normal => {}
        Integrity::Lost => {
            canvas.rounded(LOST, 4.0, Some(AMBER), None);
            canvas.text(LOST.centre(), WORDS, "GPS LOI");
        }
        Integrity::Restored => {
            canvas.rounded(RESTORED, 2.0, Some(INTEGRITY), None);
            let Point { x, y } = RESTORED.centre();
            let words = WORDS.coloured(WHITE);
            canvas.text(pt(x, y - LINE), words, "GPS");
            canvas.text(pt(x, y + LINE), words, "INTEG OK");
        }
    }
}

#[cfg(test)]
mod tests;
