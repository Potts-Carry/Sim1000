// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The minimum altitude in the window of the references.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-4-28, which shows the whole window, and in
//! #fig-2-51, to about half a unit.

use sim_glass::{Canvas, FaceId, Rect, Text, pt};
use sim1000_avionics::minimum_altitude::MinimumAltitude;
use sim1000_avionics::speed_references::Field;

use super::{UNIT, arrows, coloured, under};
use crate::colours::{BLACK, CYAN, LABEL, WHITE};
use crate::flight_display::corner::{EDGE_WIDTH, FIELD, WORDS};
use crate::flight_display::missing;

const RULE: f32 = FIELD.y + 143.0;
/// The middle of the line, where its name begins and where the word ends.
const LINE: f32 = FIELD.y + 157.0;
const NAME: f32 = FIELD.x + 8.5;
const WORD_END: f32 = FIELD.x + 176.5;
/// From the word to the arrows beside it.
const APART: f32 = 5.5;
/// The figures with their unit, and where these end.
const FIGURES: [f32; 2] = [FIELD.x + 218.5, FIELD.x + 288.5];
const FIGURES_END: f32 = FIELD.x + 287.5;
const VALUE: Text = Text::new(FaceId::Regular, 14.0, CYAN).right();

/// Draws the line, with the cursor on this field of the window.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: Option<MinimumAltitude>, cursor: Field) {
    let inside = FIELD.w - 2.0 * EDGE_WIDTH;
    canvas.fill(Rect::new(FIELD.x + EDGE_WIDTH, RULE, inside, 1.0), WHITE);
    canvas.text(pt(NAME, LINE), WORDS.coloured(LABEL).left(), "MINS");
    let word = if shown.is_some() { "BARO" } else { "Off" };
    let begin = WORD_END - canvas.width(VALUE, word);
    let colour = coloured(canvas, LINE, [begin, WORD_END], cursor == Field::Minimum);
    canvas.text(pt(WORD_END, LINE), VALUE.coloured(colour), word);
    let feet = [begin - APART, WORD_END + APART];
    arrows(canvas, LINE, feet, [shown.is_some(), shown.is_none()]);
    let figures = shown.map(|minimum| minimum.feet.to_string());
    let colour = if shown.is_none() {
        WHITE
    } else if cursor == Field::MinimumFeet {
        under(canvas, LINE, FIGURES);
        BLACK
    } else {
        CYAN
    };
    // The unit stands on the line of the figures.
    let low = LINE + (VALUE.size - UNIT.size) / 2.0;
    canvas.text(pt(FIGURES_END, low), UNIT.coloured(colour), "FT");
    let end = FIGURES_END - canvas.width(UNIT, "FT") - 1.0;
    match figures {
        Some(figures) => canvas.text(pt(end, LINE), VALUE.coloured(colour), &figures),
        None => missing::draw(canvas, pt(end - 1.0, LINE), 5, colour),
    }
}

#[cfg(test)]
mod tests;
