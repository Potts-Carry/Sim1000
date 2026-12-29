// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A question over a page or a window, which the crew answers, and what is said there without one.
//!
//! No figure shows one: its place and its size are assumed, and its colours are those of the menu.

use sim_glass::{Canvas, FaceId, LayerId, Rect, Text, pt};

use crate::colours::{BLACK, CYAN, WHITE};
use crate::multi_function_display::menu::{EDGE, GROUND};

/// How high it is.
pub(crate) const HIGH: f32 = 110.0;
const EDGE_WIDTH: f32 = 3.0;
/// From the upper edge to the middle of the first line, from one line to the next, and to the middle of the
/// answers, of which two stand so far to both sides, and three have the same distance.
const WORDS_Y: f32 = 28.0;
const PITCH: f32 = 20.0;
const ANSWERS_Y: f32 = 84.0;
const ASIDE: f32 = 50.0;
const LIT: f32 = 19.0;

const WORDS: Text = Text::new(FaceId::Regular, 12.0, WHITE);

/// The answers from the left, and the place of the one that is highlighted.
pub(crate) type Answers = (&'static [&'static str], usize);

/// Two answers, of which the first is highlighted or the second.
pub(crate) const fn two(words: &'static [&'static str; 2], is_first: bool) -> Answers {
    (words, if is_first { 0 } else { 1 })
}

/// Draws the question in two lines over `field`, with one of its answers highlighted.
pub(crate) fn draw(
    canvas: &mut Canvas<'_>,
    field: Rect,
    words: [&str; 2],
    answers: Option<Answers>,
) {
    canvas.layer(LayerId::Annunciation);
    let inset = EDGE_WIDTH / 2.0;
    let edge = Rect::new(
        field.x + inset,
        field.y + inset,
        field.w - EDGE_WIDTH,
        field.h - EDGE_WIDTH,
    );
    canvas.rounded(edge, 5.0, Some(GROUND), Some((EDGE_WIDTH, EDGE)));
    let middle = field.centre().x;
    for (line, words) in [0.0, 1.0].into_iter().zip(words) {
        let y = field.y + WORDS_Y + PITCH * line;
        canvas.text_within(pt(middle, y), WORDS, field.w - 20.0, words);
    }
    let Some((all, lit)) = answers else {
        return;
    };
    let y = field.y + ANSWERS_Y;
    let first = middle - ASIDE * (all.len() as f32 - 1.0);
    for (place, word) in all.iter().enumerate() {
        let x = first + 2.0 * ASIDE * place as f32;
        let is_lit = place == lit;
        if is_lit {
            let wide = canvas.width(WORDS, word) + 8.0;
            let ground = Rect::new(x - wide / 2.0, y - LIT / 2.0, wide, LIT);
            canvas.fill(ground, CYAN);
        }
        let colour = if is_lit { BLACK } else { CYAN };
        canvas.text(pt(x, y), WORDS.coloured(colour), word);
    }
}
