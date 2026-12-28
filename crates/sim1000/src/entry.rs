// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A name that is being entered, letter by letter.

use sim_glass::{Canvas, Rect, Text, pt};
use sim1000_avionics::user_page::Entry;

use crate::colours::{BLACK, CYAN};

/// How high the ground of the cursor is behind letters of 15 units.
pub(crate) const LIT: f32 = 21.0;
/// The room of a letter with that ground: of 15 units, and of 12.
pub(crate) const LARGE_ROOM: [f32; 2] = [13.0, LIT];
pub(crate) const ROOM: [f32; 2] = [11.0, 19.0];

/// Draws it from `left` on, each letter in a room of its own, with a dash where there is no letter. The one at
/// the cursor is dark on cyan, unless the cursor `is_dark`.
pub(crate) fn draw(
    canvas: &mut Canvas<'_>,
    [mut left, y]: [f32; 2],
    (style, [wide, high]): (Text, [f32; 2]),
    entry: Entry,
    is_dark: bool,
) {
    for (place, letter) in entry.letters.into_iter().enumerate() {
        let is_lit = !is_dark && place == entry.place;
        if is_lit {
            canvas.fill(Rect::new(left, y - high / 2.0, wide, high), CYAN);
        }
        let colour = if is_lit { BLACK } else { CYAN };
        let letter = if letter == b' ' {
            '_'
        } else {
            char::from(letter)
        };
        let word = letter.encode_utf8(&mut [0; 4]).to_owned();
        canvas.text_within(
            pt(left + wide / 2.0, y),
            style.coloured(colour),
            wide,
            &word,
        );
        left += wide;
    }
}
