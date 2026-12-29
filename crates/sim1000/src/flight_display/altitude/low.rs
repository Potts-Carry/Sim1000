// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The sign that the aircraft is too low for the final fix ahead: 02177-03b#fig-2-48.
//!
//! That figure has the sign alone. As high as the other signs beside the altimeter it is as wide as here; its place,
//! at the right of the roll scale wherever that is turned to and at the left of the selected altitude, is assumed.

use sim_glass::{Canvas, FaceId, Rect, Text};

use crate::colours::{AMBER, BLACK};

const PLACE: Rect = Rect::new(602.0, 88.0, 97.0, 19.2);
const WORDS: Text = Text::new(FaceId::Regular, 12.5, BLACK);
/// The words are so wide.
const WIDTH: f32 = 76.0;

/// Draws it.
pub(super) fn draw(canvas: &mut Canvas<'_>) {
    canvas.rounded(PLACE, 2.0, Some(AMBER), None);
    canvas.text_within(PLACE.centre(), WORDS, WIDTH, "LOW ALT");
}

#[cfg(test)]
mod tests;
