// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The windows of the lower right corner, of which one is open at a time.
//!
//! Places and sizes are derived: where they stand from 02177-03b#fig-a-1, and the rest measured in
//! #fig-1-19 and #fig-2-7.

use sim_glass::{Canvas, FaceId, LayerId, Rect, Rgba8, Text, pt};

use crate::colours::{CYAN, WHITE};

/// The whole window.
pub(super) const FIELD: Rect = Rect::new(717.0, 490.0, 306.0, 221.0);
pub(super) const EDGE_WIDTH: f32 = 3.0;
/// The middle of the title, and the line below it.
const TITLE: f32 = FIELD.y + 13.0;
const RULE: f32 = FIELD.y + 23.0;

const GROUND: Rgba8 = Rgba8::rgba(2, 2, 2, 244);
const EDGE: Rgba8 = Rgba8::rgb(160, 160, 160);
pub(super) const WORDS: Text = Text::new(FaceId::Regular, 12.0, WHITE);

/// Draws an empty window with its title over the display.
pub(super) fn draw(canvas: &mut Canvas<'_>, title: &str) {
    canvas.layer(LayerId::Annunciation);
    let inset = EDGE_WIDTH / 2.0;
    let edge = Rect::new(
        FIELD.x + inset,
        FIELD.y + inset,
        FIELD.w - EDGE_WIDTH,
        FIELD.h - EDGE_WIDTH,
    );
    canvas.rounded(edge, 5.0, Some(GROUND), Some((EDGE_WIDTH, EDGE)));
    canvas.text(pt(FIELD.centre().x, TITLE), WORDS.coloured(CYAN), title);
    let rule = Rect::new(FIELD.x + EDGE_WIDTH, RULE, FIELD.w - 2.0 * EDGE_WIDTH, 1.0);
    canvas.fill(rule, WHITE);
}
