// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page with the waypoints of the crew.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-5-34, a pixel of which is a unit, to about a unit.
//! That and the right edge come from #fig-5-30, a page of the same group with its title and its softkeys.
//! The box with the latitude and the longitude has the lines of #fig-5-33. The list is that of #fig-5-31, which
//! has one line of it. Assumed: that the others are as far apart as in #fig-5-33, and how high the box is.
//!
//! Not here yet: the map at the left, and the references.

use avionics_base::memory::Ident;
use sim_glass::{Canvas, FaceId, LayerId, Rect, Rgba8, Text, pt};
use sim1000_avionics::user_page::{Cursor, Field, Question, UserFault, UserPage};

use super::named_box::{self, EDGE, GROUND, Look};
use super::utility;
use crate::colours::{BLACK, CYAN, LABEL, WHITE};
use crate::entry;
use crate::place;
use crate::question;
use crate::scroll_bar::COLOUR as BAR_COLOUR;

/// The right part of the page, beside the map.
pub(super) const FIELD: Rect = Rect::new(
    739.7,
    utility::FIELD.y,
    utility::FIELD.x + utility::FIELD.w - 739.7,
    utility::FIELD.h,
);
/// Where something is asked.
pub(super) const ASKED: Rect = Rect::new(BOX_X, 330.0, BOX_WIDTH, question::HIGH);

/// The left edge of the boxes, their width, and where their names and their letters begin.
const BOX_X: f32 = 745.1;
const BOX_WIDTH: f32 = 273.1;
const NAME_X: f32 = 763.4;
const TEXT_X: f32 = 751.1;
/// The upper edge of each box, and how high it is.
const POINT: [f32; 2] = [73.1, 88.1];
const COMMENT: [f32; 2] = [180.7, 37.2];
const PLACE: [f32; 2] = [237.6, 64.0];
const LIST: [f32; 2] = [321.4, 262.0];
/// The lines of the first box, and what stands in them.
const IDENT_Y: f32 = 93.2;
const SYMBOL: [f32; 2] = [879.1, 92.5];
const SYMBOL_WIDE: f32 = 5.8;
const TEMPORARY_Y: f32 = 119.8;
const TEMPORARY: Rect = Rect::new(747.8, 111.3, 76.0, 17.1);
const CHECK: Rect = Rect::new(918.8, 114.6, 8.9, 9.1);
const TYPE_Y: f32 = 144.8;
const RIGHT_X: f32 = 996.2;
/// The lines of the others.
const COMMENT_Y: f32 = 200.7;
const PLACE_Y: [f32; 2] = [261.6, 285.6];
const FIRST: f32 = 342.1;
const PITCH: f32 = 30.0;
/// Where the symbol and the comment stand in a line of the list, and how much room the comment has.
const LISTED_SYMBOL: f32 = 855.7;
const LISTED_COMMENT: [f32; 2] = [877.1, 128.0];
/// The bar beside the list: its left edge, its upper edge, its width and its height.
const BAR: [f32; 4] = [1008.5, 337.4, 5.0, 230.0];

const VALUE: Text = Text::new(FaceId::Regular, 12.0, CYAN);
const WORD: Text = Text::new(FaceId::Regular, 9.3, LABEL);
/// The comments in the list. One that is longer than its room keeps its size and loses its end, since the box
/// above has the whole of that under the cursor. Basis: assumed.
const LISTED: Text = Text::new(FaceId::Regular, 10.6, WHITE).left();
const LOOK: Look = Look {
    name: Text::new(FaceId::Regular, 9.5, WHITE).left(),
    around: GROUND,
    edge: (1.0, EDGE),
};
/// A waypoint of the crew is a small square of this colour.
pub(crate) const ORANGE: Rgba8 = Rgba8::rgb(240, 133, 40);
const GREEN: Rgba8 = Rgba8::rgb(40, 220, 60);

const NO_IDENT: &str = "______";

/// Draws the page.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &UserPage) {
    canvas.layer(LayerId::Annunciation);
    canvas.fill(FIELD, GROUND);
    for (name, [top, high]) in [
        ("User Waypoint", POINT),
        ("Comment", COMMENT),
        ("Information", PLACE),
        ("User Waypoint List", LIST),
    ] {
        let whole = Rect::new(BOX_X, top, BOX_WIDTH, high);
        named_box::draw_in(canvas, &LOOK, name, NAME_X, whole);
    }
    let lit = shown.cursor.filter(|cursor| !cursor.is_dark);
    let is_lit = |field| lit.is_some_and(|cursor| cursor.field == field);
    match shown.cursor.and_then(|cursor| cursor.entry) {
        Some(entry) => entry::draw(
            canvas,
            [TEXT_X, IDENT_Y],
            (VALUE, entry::ROOM),
            entry,
            lit.is_none(),
        ),
        None => {
            let ident = shown.point.as_ref().map(|point| point.ident);
            choice(canvas, IDENT_Y, &ident, is_lit(Field::Name));
        }
    }
    temporary(canvas, shown, is_lit(Field::Temporary));
    canvas.text(pt(TEXT_X, TYPE_Y), WORD.left(), "Waypoint Type");
    let kind = if shown.point.is_some() {
        "LAT/LON"
    } else {
        "_______"
    };
    canvas.text(pt(RIGHT_X, TYPE_Y), VALUE.right(), kind);
    let ends = PLACE_Y.map(|y| pt(TEXT_X, y));
    place::draw(canvas, ends, VALUE, shown.point.map(|point| point.at));
    if let Some(point) = &shown.point {
        symbol(canvas, SYMBOL);
        canvas.text(pt(TEXT_X, COMMENT_Y), VALUE.left(), point.comment.as_str());
    }
    list(canvas, shown, lit);
}

/// A name that can be chosen. Under the cursor it is dark on cyan.
fn choice(canvas: &mut Canvas<'_>, y: f32, ident: &Option<Ident>, is_lit: bool) {
    let word = ident.as_ref().map_or(NO_IDENT, |ident| ident.as_str());
    if is_lit {
        let wide = canvas.width(VALUE, word) + 4.0;
        let [_, high] = entry::ROOM;
        let ground = Rect::new(TEXT_X - 2.0, y - high / 2.0, wide, high);
        canvas.fill(ground, CYAN);
    }
    let colour = if is_lit { BLACK } else { CYAN };
    canvas.text(pt(TEXT_X, y), VALUE.coloured(colour).left(), word);
}

/// The field that says whether the waypoint goes with the power.
fn temporary(canvas: &mut Canvas<'_>, shown: &UserPage, is_lit: bool) {
    let ground = is_lit.then_some(CYAN);
    canvas.rounded(TEMPORARY, 7.0, ground, Some((1.0, EDGE)));
    let colour = if is_lit { BLACK } else { WHITE };
    let middle = pt(TEMPORARY.centre().x, TEMPORARY_Y);
    let style = WORD.coloured(colour);
    canvas.text(middle, style, "Temporary");
    canvas.frame(CHECK, 1.0, WHITE);
    if shown.point.is_some_and(|point| point.is_temporary) {
        let (left, top) = (CHECK.x, CHECK.y);
        let sign = [
            pt(left + 1.6, top + 4.5),
            pt(left + 3.6, top + 7.1),
            pt(left + 7.5, top + 1.6),
        ];
        canvas.path(&sign, 1.5, GREEN);
    }
}

/// The symbol of a waypoint of the crew, with its left edge and its middle here.
fn symbol(canvas: &mut Canvas<'_>, [left, y]: [f32; 2]) {
    let wide = SYMBOL_WIDE;
    canvas.fill(Rect::new(left, y - wide / 2.0, wide, wide), ORANGE);
}

/// The letters of `words`, from the first on, that have room in this width.
fn beginning<'a>(canvas: &mut Canvas<'_>, style: Text, width: f32, words: &'a str) -> &'a str {
    let ends = words
        .char_indices()
        .map(|(at, letter)| at + letter.len_utf8());
    let parts = ends.filter_map(|end| words.get(..end));
    let fitting = parts.take_while(|part| canvas.width(style, part) <= width);
    fitting.last().unwrap_or("")
}

fn list(canvas: &mut Canvas<'_>, shown: &UserPage, lit: Option<Cursor>) {
    let mut y = FIRST;
    for (line, point) in shown.lines.iter().flatten().enumerate() {
        let here = Field::Listed(shown.above + line);
        let is_lit = lit.is_some_and(|cursor| cursor.field == here);
        choice(canvas, y, &Some(point.ident), is_lit);
        let [x, width] = LISTED_COMMENT;
        symbol(canvas, [LISTED_SYMBOL, y]);
        let comment = point.comment.as_str();
        let shown = beginning(canvas, LISTED, width, comment);
        canvas.text(pt(x, y), LISTED, shown);
        y += PITCH;
    }
    let lines = shown.lines.len() as f32;
    let (above, all) = (shown.above as f32, shown.all as f32);
    if all > lines {
        let [x, top, wide, high] = BAR;
        let middle = x + wide / 2.0;
        canvas.fill(Rect::new(middle - 0.5, top, 1.0, high), BAR_COLOUR);
        let thumb = (high * lines / all).max(13.0);
        let down = (high - thumb) * above / (all - lines);
        canvas.fill(Rect::new(x, top + down, wide, thumb), BAR_COLOUR);
    }
}

/// The two lines of a question. Those about deleting are assumed: the guide has a window for it and
/// not its words.
pub(super) fn words(question: &Question) -> [String; 2] {
    match question {
        Question::Make(ident) => [
            "Are you sure you want to create".to_owned(),
            format!("the new user waypoint {}?", ident.as_str()),
        ],
        Question::Delete(ident) => [
            "Are you sure you want to delete".to_owned(),
            format!("the user waypoint {}?", ident.as_str()),
        ],
        Question::DeleteAll => [
            "Are you sure you want to delete".to_owned(),
            "all user waypoints?".to_owned(),
        ],
    }
}

/// The two lines of a notice when creating a user waypoint fails. Basis: assumed.
pub(super) fn fault_words(fault: UserFault) -> [&'static str; 2] {
    match fault {
        UserFault::Full => [
            "User waypoint list is full.",
            "Delete unnecessary waypoints.",
        ],
        UserFault::Exists => ["User waypoint already exists.", ""],
    }
}

#[cfg(test)]
mod tests;
