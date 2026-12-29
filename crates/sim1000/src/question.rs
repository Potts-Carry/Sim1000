// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A question over a page or a window, which the crew answers, and what is said there without one.
//!
//! No figure shows one in two lines: its place and its size are assumed, and its colours are those of the menu. The one
//! with buttons is that of 02177-03b#fig-5-73, measured there to about one unit.

use sim_glass::{Canvas, FaceId, LayerId, Rect, Rgba8, Text, pt};

use crate::colours::{BLACK, CYAN, WHITE};
use crate::direct_to::EDGE as BUTTON_EDGE;
use crate::multi_function_display::menu::{EDGE, GROUND};

/// How high it is.
pub(crate) const HIGH: f32 = 110.0;
const EDGE_WIDTH: f32 = 3.0;
/// From the upper edge to the middle of the first line, from one line to the next, and to the middle of the
/// answers, of which two stand so far to both sides, and three have the same distance.
const WORDS_Y: f32 = 28.0;
const PITCH: f32 = 20.0;
pub(crate) const ANSWERS_Y: f32 = 84.0;
const ASIDE: f32 = 50.0;
const LIT: f32 = 19.0;

const WORDS: Text = Text::new(FaceId::Regular, 12.0, WHITE);

/// The answers from the left, and the place of the one that is highlighted.
pub(crate) type Answers = (&'static [&'static str], usize);

/// Two answers, of which the first is highlighted or the second.
pub(crate) const fn two(words: &'static [&'static str; 2], is_first: bool) -> Answers {
    (words, if is_first { 0 } else { 1 })
}

/// How wide and how high the one with buttons is.
pub(crate) const WITH_BUTTONS: [f32; 2] = [297.0, 147.0];

/// Draws the question in three lines over `field`, and below a line its two answers as buttons.
pub(crate) fn draw_with_buttons(
    canvas: &mut Canvas<'_>,
    field: Rect,
    words: [&str; 3],
    ([first, second], is_first): ([&str; 2], bool),
) {
    const LETTERS: Text = Text::new(FaceId::Regular, 14.5, WHITE);
    const BUTTONS_Y: f32 = 116.0;
    /// Hardly brighter than the ground.
    const DIVIDER: Rgba8 = Rgba8::rgb(60, 64, 66);
    canvas.layer(LayerId::Annunciation);
    let edge = field.inset(2.0);
    canvas.rounded(edge, 6.0, Some(BLACK), Some((4.0, EDGE)));
    let middle = field.centre().x;
    for (y, words) in [25.0, 51.0, 77.0].into_iter().zip(words) {
        canvas.text_within(pt(middle, field.y + y), LETTERS, field.w - 20.0, words);
    }
    let line = Rect::new(field.x + 15.0, field.y + 94.5, field.w - 30.0, 1.0);
    canvas.fill(line, DIVIDER);
    let y = field.y + BUTTONS_Y;
    canvas.text(pt(field.x + 147.0, y), LETTERS, "or");
    for (x, wide, word, is_lit) in [
        (73.0, 40.0, first, is_first),
        (223.0, 74.0, second, !is_first),
    ] {
        let [ground, colour] = if is_lit {
            [CYAN, BLACK]
        } else {
            [BLACK, WHITE]
        };
        let button = Rect::new(field.x + x - wide / 2.0, y - 12.5, wide, 25.0);
        canvas.rounded(button, 8.0, Some(ground), Some((1.0, BUTTON_EDGE)));
        canvas.text(button.centre(), LETTERS.coloured(colour), word);
    }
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
