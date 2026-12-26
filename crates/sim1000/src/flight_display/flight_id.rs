// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The identification of the flight: always in a box under the frequencies for talking, and in the window of
//! the references, where it is entered.
//!
//! Places and sizes in the window are derived: measured in 02177-03b#fig-4-28, to about half a unit. No
//! figure shows the box, so its place and its size are assumed.

use sim_glass::{Canvas, FaceId, LayerId, Rect, Text, pt};
use sim1000_avionics::flight_display::FlightDisplay;
use sim1000_avionics::flight_id::FlightId;

use super::corner::{self, EDGE_WIDTH, WORDS};
use super::missing;
use super::references::under;
use crate::colours::{BLACK, CYAN, LABEL, WHITE};

/// The box.
pub(super) const FIELD: Rect = Rect::new(904.0, 57.0, 120.0, 21.0);
/// Where the name and the letters begin there, and their middle.
const BOXED: [f32; 2] = [908.0, 924.0];
const BOXED_Y: f32 = 67.5;
const SMALL: Text = Text::new(FaceId::Regular, 11.0, WHITE).left();
const LARGE: Text = Text::new(FaceId::Regular, 14.0, WHITE).left();

/// The room of the seven lines that stand there while there is none.
const SEVEN: f32 = 75.0;

/// The line in the window: the rule above it, its middle, and where the name begins and the letters end.
const RULE: f32 = corner::FIELD.y + 192.0;
const LINE: f32 = corner::FIELD.y + 207.5;
const NAME: f32 = corner::FIELD.x + 8.5;
const END: f32 = corner::FIELD.x + 292.0;
/// The room of a letter that is being entered. All but M and W fit into it. Basis: assumed.
const CELL: f32 = 15.0;
const VALUE: Text = Text::new(FaceId::Regular, 14.0, CYAN);

/// Draws the box.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &FlightDisplay) {
    canvas.layer(LayerId::Annunciation);
    canvas.fill(FIELD, BLACK);
    let [name, begin] = BOXED;
    canvas.text(pt(name, BOXED_Y), SMALL, "ID");
    match shown.settings.flight_id.letters.written() {
        "" => missing::draw(canvas, pt(begin + SEVEN, BOXED_Y), 7, WHITE),
        written => canvas.text(pt(begin, BOXED_Y), LARGE, written),
    }
}

/// Draws the line in the window, on which the cursor stands if it `is_here`.
pub(super) fn in_window(canvas: &mut Canvas<'_>, id: &FlightId, is_here: bool) {
    let inside = corner::FIELD.w - 2.0 * EDGE_WIDTH;
    let left = corner::FIELD.x + EDGE_WIDTH;
    canvas.fill(Rect::new(left, RULE, inside, 1.0), WHITE);
    canvas.text(pt(NAME, LINE), WORDS.coloured(LABEL).left(), "Flight ID");
    if let Some(entry) = id.entry.as_ref().filter(|_| is_here) {
        let mut right = END;
        let letters = entry.letters.all().char_indices();
        for (place, letter) in letters.rev() {
            let left = right - CELL;
            let mut style = fitting(canvas, letter);
            if place == entry.place {
                under(canvas, LINE, [left, right]);
                style = style.coloured(BLACK);
            }
            if letter == ' ' {
                missing::draw(canvas, pt(right - 2.0, LINE), 1, style.colour);
            } else {
                let middle = pt(left + CELL / 2.0, LINE);
                canvas.text(middle, style, letter.encode_utf8(&mut [0; 4]));
            }
            right = left;
        }
        return;
    }
    let written = id.letters.written();
    let (wide, mut colour) = match written {
        "" => (SEVEN, WHITE),
        _ => (canvas.width(VALUE, written), CYAN),
    };
    if is_here {
        under(canvas, LINE, [END - wide, END]);
        colour = BLACK;
    }
    let end = pt(END, LINE);
    match written {
        "" => missing::draw(canvas, end, 7, colour),
        _ => canvas.text(end, VALUE.coloured(colour).right(), written),
    }
}

/// The lettering of one letter in its room: smaller for one that is too wide. Its width has the space
/// between letters in it, so no two of them touch.
fn fitting(canvas: &mut Canvas<'_>, letter: char) -> Text {
    let wide = canvas.width(VALUE, letter.encode_utf8(&mut [0; 4]));
    if wide > CELL {
        VALUE.sized(VALUE.size * CELL / wide)
    } else {
        VALUE
    }
}

#[cfg(test)]
mod tests;
