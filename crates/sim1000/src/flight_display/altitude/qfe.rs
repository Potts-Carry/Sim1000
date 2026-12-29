// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The sign that the altimeter shows heights above a field, or will: 02177-03b#fig-2-47.
//!
//! Its place and size are derived: measured in that figure, with the tape for the scale, to about half a unit. The
//! letters are lower than there, because those of this font are wider.

use sim_glass::{Canvas, FaceId, Rect, Text};
use sim1000_avionics::setup::QfeMode;

use super::FIELD;
use crate::colours::{BLACK, GREEN, WHITE};

const PLACE: Rect = Rect::new(FIELD.x - 65.7, 135.6, 38.9, 19.2);
const WORD: Text = Text::new(FaceId::Regular, 16.0, BLACK);

/// Draws the word on the colour of its state.
pub(super) fn draw(canvas: &mut Canvas<'_>, mode: QfeMode) {
    let ground = match mode {
        QfeMode::Active => GREEN,
        QfeMode::Armed => WHITE,
    };
    canvas.rounded(PLACE, 2.0, Some(ground), None);
    canvas.text(PLACE.centre(), WORD, "QFE");
}

#[cfg(test)]
mod tests;
