// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A box on a page, with its name in its upper edge.

#[cfg(test)]
pub(super) mod tests;

use sim_glass::{Canvas, FaceId, Rect, Rgba8, Text, pt};

use crate::colours::WHITE;

/// The ground of a page, that of a box on it, and the edge of the box.
pub(super) const GROUND: Rgba8 = Rgba8::rgb(54, 58, 60);
pub(super) const BOX_GROUND: Rgba8 = Rgba8::rgb(38, 42, 45);
pub(super) const EDGE: Rgba8 = Rgba8::rgb(110, 124, 132);

/// How a box looks: the letters of its name, what is around it, and its edge.
#[derive(Debug, Clone, Copy)]
pub(super) struct Look {
    pub(super) name: Text,
    pub(super) around: Rgba8,
    pub(super) edge: (f32, Rgba8),
}

/// The look on a page.
const PAGE: Look = Look {
    name: Text::new(FaceId::Regular, 11.0, WHITE).left(),
    around: GROUND,
    edge: (1.5, EDGE),
};

/// Draws the box `whole` on a page. Its name begins at `x`.
pub(super) fn draw(canvas: &mut Canvas<'_>, name: &str, x: f32, whole: Rect) {
    draw_in(canvas, &PAGE, name, x, whole);
}

/// Draws one that looks otherwise.
pub(super) fn draw_in(canvas: &mut Canvas<'_>, look: &Look, name: &str, x: f32, whole: Rect) {
    let top = whole.y;
    canvas.rounded(whole, 6.0, Some(BOX_GROUND), Some(look.edge));
    let wide = canvas.width(look.name, name);
    canvas.fill(Rect::new(x - 3.0, top - 7.0, wide + 6.0, 8.0), look.around);
    canvas.fill(Rect::new(x - 3.0, top + 1.0, wide + 6.0, 6.0), BOX_GROUND);
    canvas.text(pt(x, top), look.name, name);
}
