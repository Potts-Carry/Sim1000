// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The bar beside a list that is longer than its window.

use sim_glass::{Canvas, Rect, Rgba8, pt};

pub(crate) const COLOUR: Rgba8 = Rgba8::rgb(192, 192, 192);

/// Where a display has the bar of a list.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Bar {
    /// Its middle.
    pub(crate) x: f32,
    /// Its upper and its lower end.
    pub(crate) ends: [f32; 2],
    /// How wide its thumb is, and how high at least.
    pub(crate) thumb: [f32; 2],
}

/// Draws the bar at the right, whose thumb says which part of the list is shown. It is there while there is more.
pub(crate) fn draw(canvas: &mut Canvas<'_>, bar: &Bar, [above, lines, all]: [usize; 3]) {
    if all <= lines {
        return;
    }
    let Bar {
        x,
        ends: [top, foot],
        thumb: [wide, least],
    } = *bar;
    canvas.fill(Rect::new(x - 0.5, top, 1.0, foot - top), COLOUR);
    let [above, lines, all] = [above, lines, all].map(|count| count as f32);
    let high = ((foot - top) * lines / all).max(least);
    // From the upper to the lower end, as the list goes from its first line to its last.
    let part = above / (all - lines);
    let thumb = Rect::new(x - wide / 2.0, top + (foot - top - high) * part, wide, high);
    canvas.fill(thumb, COLOUR);
    for (end, tip) in [(top - 2.0, -3.0), (foot + 2.0, 3.0)] {
        let corners = [pt(x - 2.5, end), pt(x + 2.5, end), pt(x, end + tip)];
        canvas.polygon(&corners, COLOUR);
    }
}
