// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page with the waypoints of the crew.
//!
//! Places and sizes are derived. The width, the edges and the letters are those of the page of an airport. The
//! heights were measured in 02177-03b#fig-5-34, a pixel of which is 1.21 units by the height of its letters, and
//! in the last picture of #fig-5-31, a pixel of which is 1.75; the two agree to about two units. The list and what
//! stands below it are those of 02177-00b#fig-5-40, a pixel of which is 1.54 units. All are of a wider screen: what
//! stands in the middle has the same share of the width here. The list has one line there. Assumed: that the others
//! are as far apart as those of the box above.
//!
//! Not here yet: the map at the left.

use avionics_base::memory::Ident;
use sim_glass::{Canvas, LayerId, Point, Rect, Rgba8, Text, pt};
use sim1000_avionics::setup::{Storage, Units};
use sim1000_avionics::user_page::{Cursor, Field, Question, UserFault, UserPage};
use sim1000_avionics::user_points::MOST;

use super::named_box::{self, GROUND};
use super::utility;
use super::waypoint_page::{BOX_WIDTH, BOX_X, LOOK, NAME_X, TEXT_X, VALUE};
use crate::box_edge;
use crate::colours::{BLACK, CYAN, LABEL, ORANGE, WHITE};
use crate::entry;
use crate::question::{self, Answers};
use crate::scroll_bar::COLOUR as BAR_COLOUR;

mod reference;

/// The right part of the page, beside the map.
pub(super) const FIELD: Rect = Rect::new(
    739.7,
    utility::FIELD.y,
    utility::FIELD.x + utility::FIELD.w - 739.7,
    utility::FIELD.h,
);
/// Where something is asked.
pub(super) const ASKED: Rect = Rect::new(BOX_X, 330.0, BOX_WIDTH, question::HIGH);

/// The upper edge of each box, and how high it is.
const POINT: [f32; 2] = [79.3, 106.1];
const COMMENT: [f32; 2] = [210.3, 44.6];
const PLACE: [f32; 2] = [280.1, 106.9];
const LIST: [f32; 2] = [408.9, 288.2];
/// The lines of the first box, and what stands in them.
const IDENT_Y: f32 = 102.3;
const SYMBOL: [f32; 2] = [875.2, 102.3];
const SYMBOL_WIDE: f32 = 6.6;
const TEMPORARY_Y: f32 = 135.2;
const TEMPORARY: Rect = Rect::new(747.9, 124.7, 93.6, 21.0);
const CHECK: Rect = Rect::new(918.3, 129.7, 10.9, 11.0);
const TYPE_Y: f32 = 165.8;
/// The lines of the others.
const COMMENT_Y: f32 = 233.9;
/// A comment that is wider is drawn narrower. Basis: assumed.
const COMMENT_ROOM: f32 = 257.0;
const FIRST: f32 = 436.1;
const PITCH: f32 = 24.1;
/// Where the symbol and the comment stand in a line of the list, and how much room the comment has. By their share
/// of the width both would stand ten units further to the left, where the widest identifier still is.
const LISTED_SYMBOL: f32 = 866.0;
const LISTED_COMMENT: [f32; 2] = [886.0, 119.0];
/// The thin line below the list, and what stands under it: the height of its middle, the right end of the highest
/// number, and from there the middle of the stroke and the right end of the other number.
const RULE: Rect = Rect::new(TEXT_X, 659.4, 254.7, 1.0);
/// Uncertain: it was measured in a picture as printed, which is lighter or darker than the screen.
const RULE_COLOUR: Rgba8 = Rgba8::rgb(114, 128, 140);
const USED_Y: f32 = 678.2;
const USED_END: f32 = 1007.7;
const STROKE: f32 = 8.3;
const BEFORE: f32 = 18.2;
/// The bar beside the list: its left edge, its upper edge, its width and its height.
const BAR: [f32; 4] = [1008.5, 424.9, 5.0, 230.0];

/// What stands in a field, and the room of a letter that is being entered.
const FIELD_VALUE: Text = VALUE.coloured(CYAN);
const ROOM: [f32; 2] = [14.5, 24.0];
const WORD: Text = VALUE.sized(12.0).coloured(LABEL);
/// The comments in the list. One that is longer than its room keeps its size and loses its end, since the box
/// above has the whole of that under the cursor. Basis: assumed.
const LISTED: Text = VALUE.sized(12.0).left();
const GREEN: Rgba8 = Rgba8::rgb(0, 255, 0);

const NO_IDENT: &str = "______";

/// Draws the page.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &UserPage, units: Units) {
    canvas.layer(LayerId::Annunciation);
    canvas.fill(FIELD, GROUND);
    let list_box = (!shown.is_list_hidden).then_some(("User Waypoint List", LIST));
    let boxes = [
        ("User Waypoint", POINT),
        ("Comment", COMMENT),
        (reference::name(shown), PLACE),
    ];
    for (name, [top, high]) in boxes.into_iter().chain(list_box) {
        let whole = Rect::new(BOX_X, top, BOX_WIDTH, high);
        named_box::draw_in(canvas, &LOOK, name, NAME_X, whole);
    }
    let lit = shown.cursor.filter(|cursor| !cursor.is_dark);
    let is_lit = |field| lit.is_some_and(|cursor| cursor.field == field);
    let at = pt(TEXT_X, IDENT_Y);
    match shown.cursor.and_then(|cursor| cursor.entry) {
        Some(entry) => entry::draw(
            canvas,
            [TEXT_X, IDENT_Y],
            (FIELD_VALUE, ROOM),
            entry,
            lit.is_none(),
        ),
        None => {
            let ident = shown.point.as_ref().map(|point| point.ident);
            choice(canvas, at, ident.as_ref(), is_lit(Field::Name));
        }
    }
    temporary(canvas, shown, is_lit(Field::Temporary));
    canvas.text(pt(TEXT_X, TYPE_Y), WORD.left(), "Waypoint Type");
    reference::draw(canvas, shown, units.position);
    if let Some(point) = &shown.point {
        symbol(canvas, SYMBOL);
        comment(canvas, &point.comment, shown.cursor);
    }
    if !shown.is_list_hidden {
        list(canvas, shown, lit);
        used(canvas, shown.all);
    }
}

/// A name that can be chosen. Under the cursor it is dark on cyan.
fn choice(canvas: &mut Canvas<'_>, at: Point, ident: Option<&Ident>, is_lit: bool) {
    let word = ident.map_or(NO_IDENT, |ident| ident.as_str());
    let wide = canvas.width(VALUE, word);
    let colour = ground(canvas, at, wide, is_lit);
    canvas.text(at, VALUE.coloured(colour).left(), word);
}

/// The ground of a field that begins at `at` and is so `wide`, if it is lit, and the colour of the words on it.
fn ground(canvas: &mut Canvas<'_>, at: Point, wide: f32, is_lit: bool) -> Rgba8 {
    if !is_lit {
        return CYAN;
    }
    let [_, high] = ROOM;
    canvas.fill(
        Rect::new(at.x - 2.0, at.y - high / 2.0, wide + 4.0, high),
        CYAN,
    );
    BLACK
}

/// What is written about the waypoint, and the entry of that as the one of the name of a flight plan. Basis: assumed.
fn comment(canvas: &mut Canvas<'_>, comment: &str, cursor: Option<Cursor>) {
    let [_, high] = ROOM;
    let room = Rect::new(TEXT_X, COMMENT_Y - high / 2.0, COMMENT_ROOM, high);
    let at = pt(TEXT_X, COMMENT_Y);
    let is_lit = cursor.is_some_and(|cursor| !cursor.is_dark && cursor.field == Field::Comment);
    match cursor.and_then(|cursor| cursor.comment) {
        Some(entry) if is_lit => {
            let entered = entry.place.saturating_add(1);
            entry::draw_words(canvas, room, FIELD_VALUE, entry.written(), entered);
        }
        Some(entry) => canvas.text(at, FIELD_VALUE.left(), entry.written()),
        None if is_lit => {
            let wide = canvas.width(VALUE, comment).clamp(ROOM[0], COMMENT_ROOM) + 4.0;
            canvas.fill(Rect::new(TEXT_X - 2.0, room.y, wide, high), CYAN);
            canvas.text_within(at, VALUE.coloured(BLACK).left(), COMMENT_ROOM, comment);
        }
        None => canvas.text_within(at, FIELD_VALUE.left(), COMMENT_ROOM, comment),
    }
}

/// The field that says whether the waypoint goes with the power.
fn temporary(canvas: &mut Canvas<'_>, shown: &UserPage, is_lit: bool) {
    let ground = is_lit.then_some(CYAN);
    canvas.rounded(TEMPORARY, 8.5, ground, None);
    box_edge::draw(canvas, TEMPORARY, 8.5, 1.0);
    let colour = if is_lit { BLACK } else { WHITE };
    let middle = pt(TEMPORARY.centre().x, TEMPORARY_Y);
    let style = WORD.coloured(colour);
    canvas.text(middle, style, "Temporary");
    canvas.frame(CHECK, 1.0, WHITE);
    if shown.point.is_some_and(|point| point.is_temporary) {
        let (left, top) = (CHECK.x, CHECK.y);
        let sign = [
            pt(left + 1.9, top + 5.4),
            pt(left + 4.4, top + 8.6),
            pt(left + 9.1, top + 1.9),
        ];
        canvas.path(&sign, 1.8, GREEN);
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
        choice(canvas, pt(TEXT_X, y), Some(&point.ident), is_lit);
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

/// How many there are, and how many there can be.
fn used(canvas: &mut Canvas<'_>, all: usize) {
    canvas.fill(RULE, RULE_COLOUR);
    canvas.text(pt(TEXT_X, USED_Y), WORD.left(), "Used Waypoints");
    let most = MOST.to_string();
    canvas.text(pt(USED_END, USED_Y), VALUE.right(), &most);
    let left = USED_END - canvas.width(VALUE, &most);
    canvas.text(pt(left - STROKE, USED_Y), VALUE.sized(12.0), "/");
    canvas.text(pt(left - BEFORE, USED_Y), VALUE.right(), &all.to_string());
}

/// The two lines of a question. Those about deleting are assumed: the guide has a window for it and
/// not its words.
pub(super) fn words(question: &Question) -> [String; 2] {
    match question {
        Question::Make(ident) => [
            "Are you sure you want to create".to_owned(),
            format!("the new user waypoint {}?", ident.as_str()),
        ],
        Question::Rename { from, to } => [
            "Do you want to rename the user".to_owned(),
            format!("waypoint {} to {}?", from.as_str(), to.as_str()),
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

/// The window for how long a new waypoint is kept: its name and that of its field. How it looks, and the second of the
/// two, are assumed: the guide has its name and what can be chosen.
pub(super) const SETUP: [&str; 2] = ["Waypoint Setup", "New User Waypoints"];

/// What the field of that window has, which flashes under the cursor.
pub(super) const fn storage(storage: Storage, is_dark: bool) -> Answers {
    let has: &[&str] = match storage {
        Storage::Normal => &["Normal"],
        Storage::Temporary => &["Temporary"],
    };
    // Beyond the only one nothing is lit.
    (has, if is_dark { has.len() } else { 0 })
}

/// The two lines of a notice when a waypoint is not made or not changed. Basis: assumed.
pub(crate) const fn fault_words(fault: UserFault) -> [&'static str; 2] {
    match fault {
        UserFault::Full => [
            "User waypoint list is full.",
            "Delete unnecessary waypoints.",
        ],
        UserFault::Exists => ["User waypoint already exists.", ""],
        UserFault::Unreadable => [
            "Navigation database cannot be read.",
            "The waypoint is not changed.",
        ],
        UserFault::Itself => ["A waypoint cannot be", "its own reference."],
        UserFault::NoCrossing => ["The radials do not cross.", "The waypoint is not moved."],
        UserFault::Flown => [
            "Waypoint is in use for navigation",
            "and cannot be moved or renamed.",
        ],
        UserFault::NameFlown => ["Name is in use for navigation.", "Choose another name."],
        UserFault::NoPosition => ["NO GPS POSITION", "No waypoint is created."],
        UserFault::NoVariation => [
            "Magnetic variation is not known.",
            "The waypoint is not changed.",
        ],
    }
}

#[cfg(test)]
mod tests;
