// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The timer of the crew: above the time of day at the foot of the display, and in the window of the
//! references, where it is set.
//!
//! Places and sizes are derived: at the foot measured in 02177-03b#fig-2-1, to about a unit, and in the
//! window in #fig-2-7, to about half a unit.

use core::time::Duration;

use sim_glass::{Canvas, FaceId, LayerId, Rect, Rgba8, Text, pt};
use sim1000_avionics::speed_references::{Field, ReferencesWindow};
use sim1000_avionics::utility::{Entry, GenericTimer, direction, figures};

use super::corner::{self, WORDS};
use super::references::under;
use crate::box_edge;
use crate::colours::{BLACK, CYAN, LABEL, WHITE};

/// Where the name begins and the time ends there, and the middle of their letters.
const NAME: [f32; 2] = [903.0, 701.5];
const TIME: [f32; 2] = [1_018.7, 700.7];
const NAME_AT_FOOT: Text = Text::new(FaceId::Regular, 11.0, WHITE).left();
const TIME_AT_FOOT: Text = Text::new(FaceId::Regular, 14.0, WHITE).right();

/// The middle of the line in the window, and the rule below it.
const LINE: f32 = corner::FIELD.y + 38.0;
const RULE: f32 = corner::FIELD.y + 53.0;
/// Where the name and the time begin, the middle of the direction, and the button.
const LABEL_X: f32 = corner::FIELD.x + 8.5;
const FIRST: f32 = corner::FIELD.x + 73.0;
const COUNTS: f32 = corner::FIELD.x + 170.5;
const BUTTON: Rect = Rect::new(corner::FIELD.x + 198.0, corner::FIELD.y + 28.0, 79.0, 22.0);
/// The room of a figure and of a colon.
const FIGURE: f32 = 9.2;
const COLON: f32 = 6.8;
const VALUE: Text = Text::new(FaceId::Regular, 14.0, CYAN);
const GROUND: Rgba8 = Rgba8::rgb(0, 0, 0);

/// Draws the time that the timer shows at the foot.
pub(super) fn at_foot(canvas: &mut Canvas<'_>, time: Duration) {
    canvas.layer(LayerId::Annunciation);
    let [x, y] = NAME;
    canvas.text(pt(x, y), NAME_AT_FOOT, "TMR");
    let [a, b, c, d, e, f] = figures(time);
    // The hours have a second figure only when they need it. Basis: assumed.
    let first = if a == 0 { String::new() } else { a.to_string() };
    let [x, y] = TIME;
    let written = format!("{first}{b}:{c}{d}:{e}{f}");
    canvas.text(pt(x, y), TIME_AT_FOOT, &written);
}

/// Draws the line in the window: from where the timer counts, which way, and the button.
pub(super) fn in_window(canvas: &mut Canvas<'_>, timer: &GenericTimer, window: &ReferencesWindow) {
    canvas.text(pt(LABEL_X, LINE), WORDS.coloured(LABEL).left(), "Timer");
    let (shown, place) = match window.entry {
        Some(Entry::Time(entered, place)) => (entered, Some(place)),
        _ => (figures(timer.time), None),
    };
    time(canvas, shown, window.field == Field::Time, place);

    let counts = match window.entry {
        Some(Entry::Counts(chosen)) => chosen,
        _ => timer.counts,
    };
    let is_here = window.field == Field::Counts;
    word(canvas, [COUNTS, LINE], VALUE, direction(counts), is_here);

    canvas.rounded(BUTTON, 10.0, Some(GROUND), None);
    box_edge::draw(canvas, BUTTON, 10.0, 1.0);
    let style = VALUE.coloured(WHITE);
    let is_here = window.field == Field::Button;
    let middle = [BUTTON.centre().x, LINE];
    word(canvas, middle, style, timer.button.name(), is_here);

    let inside = corner::FIELD.w - 2.0 * corner::EDGE_WIDTH;
    let left = corner::FIELD.x + corner::EDGE_WIDTH;
    canvas.fill(Rect::new(left, RULE, inside, 1.0), WHITE);
}

/// A word with its middle here, and under the cursor if it `is_here`.
fn word(canvas: &mut Canvas<'_>, [x, y]: [f32; 2], style: Text, word: &str, is_here: bool) {
    let half = canvas.width(style, word) / 2.0;
    let style = if is_here {
        under(canvas, y, [x - half, x + half]);
        style.coloured(BLACK)
    } else {
        style
    };
    canvas.text(pt(x, y), style, word);
}

/// The figures of a time. The cursor stands on the one at `place`, or on all of them.
fn time(canvas: &mut Canvas<'_>, figures: [u8; 6], is_here: bool, place: Option<usize>) {
    let mut left = FIRST;
    for (number, figure) in figures.iter().enumerate() {
        // A colon stands before every third figure.
        if number == 2 || number == 4 {
            let is_lit = is_here && place.is_none();
            cell(canvas, [left, COLON], ":", is_lit);
            left += COLON;
        }
        let is_lit = is_here && place.is_none_or(|place| place == number);
        cell(canvas, [left, FIGURE], &figure.to_string(), is_lit);
        left += FIGURE;
    }
}

/// One letter in its room.
fn cell(canvas: &mut Canvas<'_>, [left, wide]: [f32; 2], letter: &str, is_lit: bool) {
    let mut style = VALUE;
    if is_lit {
        under(canvas, LINE, [left, left + wide]);
        style = style.coloured(BLACK);
    }
    canvas.text(pt(left + wide / 2.0, LINE), style, letter);
}

#[cfg(test)]
mod tests;
