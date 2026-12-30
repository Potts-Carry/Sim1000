// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window with the settings of the maps, at the right side of the screen.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-5-8, and enlarged until it is as high as the page.

mod list;

use sim_glass::{Align, Canvas, FaceId, LayerId, Rect, Rgba8, Text, pt};
use sim1000_avionics::map::{MapSettings, SettingLine, SettingPart, SettingValue, TimeForm};

use super::menu::{EDGE, EDGE_WIDTH, GROUND};
use super::named_box::{self, Look};
use crate::colours::{BLACK, CYAN, GREEN, IDLE, WHITE};
use crate::entry::draw_number;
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
/// The dark ground of the values, as it is with one line.
const VALUES: Rect = Rect::new(881.0, 180.0, 131.0, 34.0);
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

/// How far the name of a setting that belongs to the one above it stands to the right of that.
const INDENT: f32 = 15.0;
/// How far the ground of the values goes above the middle of the first line and below that of the last.
const ABOVE: f32 = FIRST - VALUES.y;

/// The middle of this line, counted from zero.
fn line_at(place: usize) -> f32 {
    FIRST + PITCH * place as f32
}

/// Draws the window over the page.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &MapSettings) {
    canvas.layer(LayerId::Annunciation);
    let edge = FIELD.inset(EDGE_WIDTH / 2.0);
    canvas.rounded(edge, 5.0, Some(GROUND), Some((EDGE_WIDTH, EDGE)));
    let middle = FIELD.centre().x;
    canvas.text(pt(middle, HEAD), LETTERS, "Map Settings");
    named_box::draw_in(canvas, &LOOK, "Group", GROUP_NAME, GROUP);
    let look = look(shown.is_on_group && !shown.is_dark, true);
    let group = SettingValue::Group(shown.group);
    value(canvas, GROUP_AT, Align::Left, group, look);
    let lines = || shown.lines.iter().flatten().enumerate();
    if let Some((last, _)) = lines().last() {
        let foot = line_at(last) + ABOVE;
        canvas.fill(
            Rect::new(VALUES.x, VALUES.y, VALUES.w, foot - VALUES.y),
            BLACK,
        );
    }
    for (place, line) in lines() {
        draw_line(canvas, line_at(place), line, shown.is_dark);
    }
    canvas.text(pt(middle, HINT), LETTERS, "Press FMS Knob To Return");
    if let Some(list) = &shown.list {
        list::draw(canvas, list);
    }
}

fn draw_line(canvas: &mut Canvas<'_>, y: f32, line: &SettingLine, is_dark: bool) {
    let colour = if line.is_available { WHITE } else { IDLE };
    let left = if line.is_indented {
        NAME + INDENT
    } else {
        NAME
    };
    canvas.text(pt(left, y), LETTERS.left().coloured(colour), line.name);
    let look = |part| look(line.cursor == Some(part) && !is_dark, line.is_available);
    if let Some(word) = line.word {
        let left = match word {
            SettingValue::Switch(_) => SWITCH,
            _ => WORD,
        };
        let look = look(SettingPart::Word);
        let right = value(canvas, [left, y], Align::Left, word, look);
        if let SettingValue::Switch(is_on) = word {
            let [from, long, half] = ARROW;
            // Off stands before on.
            for (foot, side, is_way) in [(left - from, -1.0, is_on), (right + from, 1.0, !is_on)] {
                let corners = [
                    pt(foot, y - half),
                    pt(foot + side * long, y),
                    pt(foot, y + half),
                ];
                let is_way = is_way && line.is_available;
                canvas.polygon(&corners, if is_way { GREEN } else { NO_WAY });
            }
        }
    }
    if let Some(SettingValue::Entry(entry, form)) = &line.value {
        let (unit, sign) = match form {
            TimeForm::Minutes => ("min", None),
            TimeForm::HoursAndMinutes => ("", Some(('+', 2))),
        };
        let left = RANGE - canvas.width(VALUE, unit);
        canvas.text(pt(left, y), VALUE.left(), unit);
        draw_number(canvas, [left, y], (VALUE, LIT[1]), (entry, is_dark), sign);
    } else if let Some(its) = line.value {
        let look = look(SettingPart::Value);
        value(canvas, [RANGE, y], Align::Right, its, look);
    }
}

/// How a value is written: the colour of its letters, and whether the cursor stands on it.
type ValueLook = (Rgba8, bool);

const fn look(is_lit: bool, is_available: bool) -> ValueLook {
    match (is_lit, is_available) {
        (true, _) => (BLACK, true),
        (false, true) => (CYAN, false),
        (false, false) => (IDLE, false),
    }
}

/// The word or the figure, and the unit behind it in smaller letters.
fn written(value: SettingValue) -> (String, &'static str) {
    match value {
        SettingValue::Range(range) => map::written(range),
        SettingValue::Time(minutes, TimeForm::Minutes) => (format!("{minutes}min"), ""),
        SettingValue::Time(minutes, TimeForm::HoursAndMinutes) => {
            (format!("{}+{:02}", minutes / 60, minutes % 60), "")
        }
        _ => (value.word().unwrap_or_default().to_owned(), ""),
    }
}

/// How wide it is.
fn width(canvas: &mut Canvas<'_>, value: SettingValue) -> f32 {
    let (word, unit) = written(value);
    canvas.width(VALUE, &word) + canvas.width(UNIT, unit)
}

/// Writes a value with its unit, on the ground of the cursor where that stands. Where it ends.
fn value(
    canvas: &mut Canvas<'_>,
    [x, y]: [f32; 2],
    align: Align,
    value: SettingValue,
    (colour, is_lit): ValueLook,
) -> f32 {
    let wide = width(canvas, value);
    let left = if align == Align::Right { x - wide } else { x };
    if is_lit {
        let [beside, high] = LIT;
        let ground = Rect::new(left - beside, y - high / 2.0, wide + 2.0 * beside, high);
        canvas.fill(ground, CYAN);
    }
    let [figures, small] = [VALUE, UNIT].map(|text| text.coloured(colour));
    let (word, unit) = written(value);
    let runs = [(figures, word.as_str()), (small, unit)];
    canvas.runs(pt(left, y), Align::Left, &runs);
    left + wide
}

#[cfg(test)]
mod tests;
