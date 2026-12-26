// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The letter of the marker beacon that is heard, at the left of the altitude: 02177-03b#fig-2-49.
//!
//! Its place and size are derived: measured in #fig-2-11, which has the original size, to about half a unit.

use sim_glass::{Canvas, FaceId, Rect, Text};
use sim1000_avionics::flight_display::Marker;

use super::FIELD;
use crate::colours::{AMBER, BLACK, CYAN, WHITE};

const PLACE: Rect = Rect::new(FIELD.x - 28.6, 125.8, 26.0, 21.0);
const LETTER: Text = Text::new(FaceId::Regular, 15.3, BLACK);

/// Draws the letter in the colour of its beacon.
pub(super) fn draw(canvas: &mut Canvas<'_>, marker: Marker) {
    let (letter, colour) = match marker {
        Marker::Outer => ("O", CYAN),
        Marker::Middle => ("M", AMBER),
        Marker::Inner => ("I", WHITE),
    };
    canvas.rounded(PLACE, 3.5, Some(colour), None);
    canvas.text(PLACE.centre(), LETTER, letter);
}

#[cfg(test)]
mod tests;
