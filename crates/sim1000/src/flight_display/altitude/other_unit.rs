// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The altitude and the selected one in the unit that the tape does not have, in two small boxes on it.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-2-8, to about half a unit.

use sim_glass::{Align, Canvas, FaceId, Rect, Rgba8, Text, pt};
use sim1000_avionics::flight_display::HeightUnit;

use super::FEET_PER_METER;
use crate::colours::{BOX, CYAN, WHITE};

/// The box of the selected altitude hangs under its large one, that of the altitude stands over the pointer.
const SELECTED: Rect = Rect::new(727.2, 115.0, 78.3, 21.3);
const PRESENT: Rect = Rect::new(726.0, 222.0, 80.2, 25.3);
/// The right end of the letters.
const RIGHT: f32 = 800.8;
const FIGURES: Text = Text::new(FaceId::Regular, 15.0, WHITE);
const NAME: Text = Text::new(FaceId::Regular, 11.5, WHITE);

/// Draws the selected altitude.
pub(super) fn selected(canvas: &mut Canvas<'_>, tape: HeightUnit, feet: f64) {
    canvas.fill(SELECTED, BOX);
    words(canvas, SELECTED, tape, feet, CYAN);
}

/// Draws the altitude.
pub(super) fn present(canvas: &mut Canvas<'_>, tape: HeightUnit, feet: f64) {
    canvas.rounded(PRESENT, 4.0, Some(BOX), None);
    words(canvas, PRESENT, tape, feet, WHITE);
}

fn words(canvas: &mut Canvas<'_>, field: Rect, tape: HeightUnit, feet: f64, colour: Rgba8) {
    let (height, name) = match tape {
        HeightUnit::Feet => (feet / FEET_PER_METER, "M"),
        // No figure shows it. Basis of its name: assumed.
        HeightUnit::Meters => (feet, "FT"),
    };
    let figures = format!("{}", height.round() as i32);
    let runs = [
        (FIGURES.coloured(colour), figures.as_str()),
        (NAME.coloured(colour), name),
    ];
    canvas.runs(pt(RIGHT, field.centre().y), Align::Right, &runs);
}

#[cfg(test)]
mod tests;
