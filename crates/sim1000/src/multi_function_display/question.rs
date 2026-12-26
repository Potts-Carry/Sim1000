// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A question over a page, which the crew answers with yes or no.
//!
//! No figure shows one: its place and its size are assumed, and its colours are those of the menu.

use sim_glass::{Canvas, FaceId, LayerId, Rect, Text, pt};

use super::menu::{EDGE, GROUND};
use crate::colours::{BLACK, CYAN, WHITE};

pub(super) const FIELD: Rect = Rect::new(640.0, 330.0, 334.0, 110.0);
const EDGE_WIDTH: f32 = 3.0;
/// The middle of the two lines, from one to the next, and the middle of the answers.
const WORDS_Y: f32 = FIELD.y + 28.0;
const PITCH: f32 = 20.0;
const ANSWERS_Y: f32 = FIELD.y + 84.0;
const YES_X: f32 = FIELD.x + 117.0;
const NO_X: f32 = FIELD.x + 217.0;
const HIGH: f32 = 19.0;

const WORDS: Text = Text::new(FaceId::Regular, 12.0, WHITE);

/// Draws the question in two lines, with yes or no highlighted.
pub(super) fn draw(canvas: &mut Canvas<'_>, words: [&str; 2], is_yes: bool) {
    canvas.layer(LayerId::Annunciation);
    let inset = EDGE_WIDTH / 2.0;
    let edge = Rect::new(
        FIELD.x + inset,
        FIELD.y + inset,
        FIELD.w - EDGE_WIDTH,
        FIELD.h - EDGE_WIDTH,
    );
    canvas.rounded(edge, 5.0, Some(GROUND), Some((EDGE_WIDTH, EDGE)));
    let middle = FIELD.centre().x;
    for (line, words) in [0.0, 1.0].into_iter().zip(words) {
        let y = WORDS_Y + PITCH * line;
        canvas.text_within(pt(middle, y), WORDS, FIELD.w - 20.0, words);
    }
    for (word, x, is_lit) in [("Yes", YES_X, is_yes), ("No", NO_X, !is_yes)] {
        if is_lit {
            let wide = canvas.width(WORDS, word) + 8.0;
            let ground = Rect::new(x - wide / 2.0, ANSWERS_Y - HIGH / 2.0, wide, HIGH);
            canvas.fill(ground, CYAN);
        }
        let colour = if is_lit { BLACK } else { CYAN };
        canvas.text(pt(x, ANSWERS_Y), WORDS.coloured(colour), word);
    }
}
