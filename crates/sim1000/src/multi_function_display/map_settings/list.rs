// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The list from which the crew chooses a group, a range or another value that has more than two.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-8-3, whose window is as wide as this one. That it opens above
//! the field where there is no room below, and the bar beside a longer one, are assumed.

use sim_glass::{Align, Canvas, Rect};
use sim1000_avionics::map::{SettingList, SettingPart};

use super::{EDGE, EDGE_WIDTH, FIELD, GROUP_AT, LIT, WORD, line_at, value, width};
use crate::colours::{BLACK, CYAN, IDLE, WHITE};
use crate::scroll_bar::{self, Bar};

const PITCH: f32 = 21.2;
/// From the middle of the field to the nearer edge, and from an edge to the middle of the line next to it.
const BELOW: f32 = 19.5;
const MARGIN: f32 = 22.5;
/// From the left edge to the letters, and from the widest of them to the right edge.
const BESIDE: f32 = 11.5;
/// How much wider it is with a bar.
const WITH_BAR: f32 = 12.0;
/// Where it ends at the right if its field does.
const RIGHT: f32 = 1_021.0;

/// Where it lies while its widest entry is so wide.
fn field(list: &SettingList, wide: f32) -> Rect {
    let many = list.choices.iter().flatten().count();
    let high = PITCH.mul_add(many.saturating_sub(1) as f32, 2.0 * MARGIN);
    let more = if list.all > many { WITH_BAR } else { 0.0 };
    let wide = wide + 2.0 * BESIDE + more;
    let (left, y) = match list.field {
        None => (GROUP_AT[0] - BESIDE, GROUP_AT[1]),
        Some((line, SettingPart::Word)) => (WORD - BESIDE, line_at(line)),
        Some((line, SettingPart::Value)) => (RIGHT - wide, line_at(line)),
    };
    let top = if y + BELOW + high > FIELD.bottom() {
        y - BELOW - high
    } else {
        y + BELOW
    };
    Rect::new(left, top, wide, high)
}

/// Draws the list over the window. What is chosen is dark on cyan.
pub(super) fn draw(canvas: &mut Canvas<'_>, list: &SettingList) {
    let choices = || list.choices.iter().flatten();
    let wide = choices().fold(0.0_f32, |wide, one| wide.max(width(canvas, one.value)));
    let field = field(list, wide);
    let edge = field.inset(EDGE_WIDTH / 2.0);
    canvas.rounded(edge, 5.0, Some(BLACK), Some((EDGE_WIDTH, EDGE)));
    let left = field.x + BESIDE;
    for (place, choice) in choices().enumerate() {
        let y = PITCH.mul_add(place as f32, field.y + MARGIN);
        let is_lit = place == list.lit;
        if is_lit {
            let [beside, high] = LIT;
            let ground = Rect::new(left - beside, y - high / 2.0, wide + 2.0 * beside, high);
            canvas.fill(ground, CYAN);
        }
        let colour = match (is_lit, choice.is_available) {
            (true, _) => BLACK,
            (false, true) => WHITE,
            (false, false) => IDLE,
        };
        value(
            canvas,
            [left, y],
            Align::Left,
            choice.value,
            (colour, false),
        );
    }
    let bar = Bar {
        x: field.right() - EDGE_WIDTH - 7.0,
        ends: [field.y + 14.0, field.bottom() - 14.0],
        thumb: [5.0, 18.0],
    };
    scroll_bar::draw(canvas, &bar, [list.above, choices().count(), list.all]);
}
