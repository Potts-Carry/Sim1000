// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A name that is being entered, letter by letter.

use sim_glass::{Canvas, Rect, Text, pt};
use sim1000_avionics::user_page::Entry;

use crate::colours::{BLACK, CYAN};

/// The room of a letter, and how high the ground of the cursor is.
const CELL: f32 = 13.0;
pub(crate) const LIT: f32 = 21.0;

/// Draws it from `left` on, with a dash where there is no letter. The one at the cursor is dark on cyan,
/// unless the cursor `is_dark`.
pub(crate) fn draw(
    canvas: &mut Canvas<'_>,
    [mut left, y]: [f32; 2],
    style: Text,
    entry: Entry,
    is_dark: bool,
) {
    for (place, letter) in entry.letters.into_iter().enumerate() {
        let is_lit = !is_dark && place == entry.place;
        if is_lit {
            canvas.fill(Rect::new(left, y - LIT / 2.0, CELL, LIT), CYAN);
        }
        let colour = if is_lit { BLACK } else { CYAN };
        let letter = if letter == b' ' {
            '_'
        } else {
            char::from(letter)
        };
        let word = letter.encode_utf8(&mut [0; 4]).to_owned();
        canvas.text_within(
            pt(left + CELL / 2.0, y),
            style.coloured(colour),
            CELL,
            &word,
        );
        left += CELL;
    }
}
