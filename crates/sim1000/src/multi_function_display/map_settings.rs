// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window with the settings of the maps, at the right side of the screen.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-5-8, and enlarged until it is as high as the page.

use sim_glass::{Align, Canvas, FaceId, LayerId, Rect, Rgba8, Text, pt};
use sim1000_avionics::map::{MapRange, MapSettings, SettingLine, SettingPart};

use super::menu::{EDGE, EDGE_WIDTH, GROUND};
use super::named_box::{self, Look};
use crate::colours::{BLACK, CYAN, GREEN, WHITE};
use crate::map;

/// The whole window.
pub(super) const FIELD: Rect = Rect::new(730.0, 56.0, 292.0, 682.0);
/// The middle of the heading and of the hint at the foot.
const HEAD: f32 = 84.0;
const HINT: f32 = 702.0;
/// The box with the group, where its name begins, and the group in it.
const GROUP: Rect = Rect::new(752.0, 108.0, 260.0, 45.0);
const GROUP_NAME: f32 = 772.0;
const GROUP_AT: [f32; 2] = [757.0, 132.0];
/// The dark ground of the values.
const VALUES: Rect = Rect::new(881.0, 180.0, 131.0, 486.0);
/// The middle of the first line, and from one to the next. Where the names begin, where the words begin, and where
/// the ranges end.
const FIRST: f32 = 197.0;
const PITCH: f32 = 32.2;
const NAME: f32 = 744.0;
const WORD: f32 = 893.0;
const SWITCH: f32 = 899.0;
const RANGE: f32 = 1_008.0;
/// The ground of the cursor: how far it reaches beyond the letters, and how high it is.
const LIT: [f32; 2] = [3.0, 20.0];
/// The arrows beside a switch: from the word to the foot, how long it is, and half its foot.
const ARROW: [f32; 3] = [5.0, 5.5, 4.5];
const NO_WAY: Rgba8 = Rgba8::rgb(90, 94, 96);
const LETTERS: Text = Text::new(FaceId::Regular, 12.0, WHITE);
const VALUE: Text = Text::new(FaceId::Regular, 13.0, CYAN);
const UNIT: Text = VALUE.sized(9.5);
const LOOK: Look = Look {
    name: LETTERS.sized(11.0).left(),
    around: GROUND,
    edge: 1.0,
};

/// Draws the window over the page.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &MapSettings) {
    canvas.layer(LayerId::Annunciation);
    let edge = FIELD.inset(EDGE_WIDTH / 2.0);
    canvas.rounded(edge, 5.0, Some(GROUND), Some((EDGE_WIDTH, EDGE)));
    let middle = FIELD.centre().x;
    canvas.text(pt(middle, HEAD), LETTERS, "Map Settings");
    named_box::draw_in(canvas, &LOOK, "Group", GROUP_NAME, GROUP);
    let is_lit = shown.is_on_group && !shown.is_dark;
    value(
        canvas,
        GROUP_AT,
        Align::Left,
        (shown.group.name(), ""),
        is_lit,
    );
    canvas.fill(VALUES, BLACK);
    for (place, line) in shown.lines.iter().flatten().enumerate() {
        let y = FIRST + PITCH * place as f32;
        draw_line(canvas, y, line, shown.is_dark);
    }
    canvas.text(pt(middle, HINT), LETTERS, "Press FMS Knob To Return");
}

fn draw_line(canvas: &mut Canvas<'_>, y: f32, line: &SettingLine, is_dark: bool) {
    canvas.text(pt(NAME, y), LETTERS.left(), line.name);
    let is_lit = |part| line.cursor == Some(part) && !is_dark;
    let left = line.is_on.map_or(WORD, |_| SWITCH);
    let right = value(
        canvas,
        [left, y],
        Align::Left,
        (line.word, ""),
        is_lit(SettingPart::Word),
    );
    if let Some(is_on) = line.is_on {
        let [from, long, half] = ARROW;
        // Off stands before on.
        for (foot, side, is_way) in [(left - from, -1.0, is_on), (right + from, 1.0, !is_on)] {
            let corners = [
                pt(foot, y - half),
                pt(foot + side * long, y),
                pt(foot, y + half),
            ];
            canvas.polygon(&corners, if is_way { GREEN } else { NO_WAY });
        }
    }
    if let Some(range) = line.range {
        draw_range(canvas, y, range, is_lit(SettingPart::Range));
    }
}

fn draw_range(canvas: &mut Canvas<'_>, y: f32, range: MapRange, is_lit: bool) {
    let (figure, unit) = map::written(range);
    value(canvas, [RANGE, y], Align::Right, (&figure, unit), is_lit);
}

/// Writes a value with its unit, black on the ground of the cursor where that stands. Where it ends.
fn value(
    canvas: &mut Canvas<'_>,
    [x, y]: [f32; 2],
    align: Align,
    (word, unit): (&str, &str),
    is_lit: bool,
) -> f32 {
    let wide = canvas.width(VALUE, word) + canvas.width(UNIT, unit);
    let left = if align == Align::Right { x - wide } else { x };
    let mut letters = [VALUE, UNIT];
    if is_lit {
        let [beside, high] = LIT;
        let ground = Rect::new(left - beside, y - high / 2.0, wide + 2.0 * beside, high);
        canvas.fill(ground, CYAN);
        letters = letters.map(|text| text.coloured(BLACK));
    }
    let [figures, small] = letters;
    canvas.runs(pt(left, y), Align::Left, &[(figures, word), (small, unit)]);
    left + wide
}

#[cfg(test)]
mod tests;
