// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The scale at the left of the tape, and the glideslope on it.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-2-11, which has the original size, to about half
//! a unit.

use sim_glass::{Canvas, FaceId, Point, Rect, Rgba8, Text, pt};
use sim1000_avionics::glideslope::Glideslope;

use super::FIELD;
use crate::colours::{BOX, FIGURES, GREEN, RIM, SCALE, WHITE};

/// The ground of the scale, and the box with its letter above it.
pub(super) const GROUND: Rect = Rect::new(FIELD.x - 24.5, 175.5, 24.5, 215.5);
const LETTER: Rect = Rect::new(GROUND.x, 153.0, GROUND.w, 22.5);
/// The middle, and how far the two dots on each side are from it; the second one is a deviation of one.
pub(super) const MIDDLE: Point = pt(GROUND.x + 12.6, FIELD.y + FIELD.h / 2.0);
const DOTS: [f32; 2] = [43.3, 86.5];
const DOT: f32 = 3.2;
/// Half the diamond, across and along.
const DIAMOND: [f32; 2] = [8.3, 10.3];
/// How far the diamond goes: to where it still is on the ground of the scale. Basis: assumed.
const STOP: f32 = 95.0;
/// The words in the place of the diamond, one above the other. Basis of their places: assumed.
const WORDS: Text = Text::new(FaceId::Regular, 9.0, WHITE);
const APART: f32 = 6.5;

/// Draws the scale with the `letter` above it that says what it is of.
pub(super) fn scale(canvas: &mut Canvas<'_>, letter: &str, colour: Rgba8) {
    canvas.fill(GROUND, SCALE);
    canvas.fill(LETTER, SCALE);
    canvas.frame(LETTER, 1.0, RIM);
    let style = Text::new(FaceId::Regular, 15.0, colour);
    canvas.text(pt(MIDDLE.x, LETTER.centre().y), style, letter);
    for dot in DOTS {
        for side in [-1.0, 1.0] {
            canvas.ring(pt(MIDDLE.x, MIDDLE.y + side * dot), DOT, 1.2, FIGURES);
        }
    }
}

/// How high on the scale something stands that is so far `above`; the second dot is one.
pub(super) fn height(above: f64) -> f32 {
    let [_, one] = DOTS;
    MIDDLE.y - (above as f32 * one).clamp(-STOP, STOP)
}

/// Draws the scale and the glideslope on it.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: Glideslope) {
    scale(canvas, "G", GREEN);
    match shown {
        Glideslope::Above(above) => diamond(canvas, height(above)),
        Glideslope::AtStop { above } => {
            let y = MIDDLE.y - if above { STOP } else { -STOP };
            diamond(canvas, y);
        }
        Glideslope::Missing => missing(canvas, "GS"),
    }
}

/// Draws the words that there is no such thing in the place of its diamond.
pub(super) fn missing(canvas: &mut Canvas<'_>, what: &str) {
    let field = Rect::new(GROUND.x, MIDDLE.y - 14.0, GROUND.w, 28.0);
    canvas.fill(field, BOX);
    for (word, side) in [("NO", -1.0), (what, 1.0)] {
        canvas.text(pt(MIDDLE.x, MIDDLE.y + side * APART), WORDS, word);
    }
}

fn diamond(canvas: &mut Canvas<'_>, y: f32) {
    let [half, long] = DIAMOND;
    let corners = [
        pt(MIDDLE.x, y - long),
        pt(MIDDLE.x + half, y),
        pt(MIDDLE.x, y + long),
        pt(MIDDLE.x - half, y),
    ];
    canvas.polygon(&corners, GREEN);
}

#[cfg(test)]
mod tests;
