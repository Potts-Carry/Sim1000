// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The options of a page menu, which both displays draw alike and each in its own places.

use sim_glass::{Canvas, Rect, Text, pt};
use sim1000_avionics::menu::Menu;

use crate::bar;
use crate::colours::{BLACK, CYAN, IDLE, WHITE};
use crate::scroll_bar::{self, Bar};

/// The option that has the sign of the direct-to behind its letters.
const WITH_SIGN: &str = "VNV";
/// From the letters to the sign, how long its arrow is, and how far into that the letter of the sign begins.
/// Derived: 02177-03b#fig-5-62.
const SIGN: [f32; 3] = [5.0, 19.0, 3.0];

/// Where a display has the options, and how large.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Places {
    /// Where the letters begin, the middle of the first line, and from one to the next.
    pub(crate) left: f32,
    pub(crate) first: f32,
    pub(crate) pitch: f32,
    /// The ground of the highlighted one: where it begins, and its width and height.
    pub(crate) lit: [f32; 3],
    /// How many lines there are at most.
    pub(crate) lines: usize,
    /// The letters.
    pub(crate) letters: Text,
    /// The scroll bar.
    pub(crate) bar: Bar,
}

impl Places {
    /// How many lines the window has for this menu.
    pub(crate) fn shown(&self, menu: &Menu) -> usize {
        menu.options().count().min(self.lines)
    }
}

/// Draws the options that are to be seen, and the scroll bar when there are more.
pub(crate) fn draw(canvas: &mut Canvas<'_>, places: &Places, menu: &Menu) {
    let above = menu.above(places.lines);
    let [left, wide, high] = places.lit;
    let options = menu.options().enumerate();
    let mut y = places.first;
    for (line, option) in options.skip(above).take(places.lines) {
        let is_highlighted = menu.highlighted == Some(line);
        if is_highlighted {
            canvas.fill(Rect::new(left, y - high / 2.0, wide, high), CYAN);
        }
        let colour = match (option.is_available, is_highlighted) {
            (false, _) => IDLE,
            (true, true) => BLACK,
            (true, false) => WHITE,
        };
        let letters = places.letters.coloured(colour);
        canvas.text_within(pt(places.left, y), letters, wide - 4.0, option.label);
        if option.label == WITH_SIGN {
            let [gap, length, inside] = SIGN;
            let from = places.left + canvas.width(letters, option.label) + gap;
            canvas.text(pt(from + inside, y), letters, "D");
            bar::arrow(canvas, pt(from, y), length, colour);
        }
        y += places.pitch;
    }
    let all = menu.options().count();
    scroll_bar::draw(canvas, &places.bar, [above, places.lines, all]);
}

#[cfg(test)]
mod tests;
