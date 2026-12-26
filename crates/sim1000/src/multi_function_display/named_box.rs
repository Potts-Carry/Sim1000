// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A box on a page, with its name in its upper edge.

use sim_glass::{Canvas, FaceId, Rect, Rgba8, Text, pt};

use crate::colours::WHITE;

/// The ground of a page, that of a box on it, and the edge of the box.
pub(super) const GROUND: Rgba8 = Rgba8::rgb(54, 58, 60);
const BOX_GROUND: Rgba8 = Rgba8::rgb(38, 42, 45);
pub(super) const EDGE: Rgba8 = Rgba8::rgb(110, 124, 132);

const NAME: Text = Text::new(FaceId::Regular, 11.0, WHITE).left();

/// Draws the box `whole`, whose name begins at `x`.
pub(super) fn draw(canvas: &mut Canvas<'_>, name: &str, x: f32, whole: Rect) {
    let top = whole.y;
    canvas.rounded(whole, 6.0, Some(BOX_GROUND), Some((1.5, EDGE)));
    let wide = canvas.width(NAME, name);
    canvas.fill(Rect::new(x - 3.0, top - 7.0, wide + 6.0, 8.0), GROUND);
    canvas.fill(Rect::new(x - 3.0, top + 1.0, wide + 6.0, 6.0), BOX_GROUND);
    canvas.text(pt(x, top), NAME, name);
}
