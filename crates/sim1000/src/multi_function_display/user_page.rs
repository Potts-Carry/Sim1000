// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page with the waypoints of the crew.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-5-34, scaled so that its boxes are as wide as
//! that of the active flight plan, to about a unit. The figure ends above the list, whose place is assumed,
//! and it has the box with the references where that with the latitude and the longitude is here.
//!
//! Not here yet: the map at the left, and the references.

use avionics_base::memory::Ident;
use sim_glass::{Canvas, FaceId, LayerId, Rect, Rgba8, Text, pt};
use sim1000_avionics::user_page::{Cursor, Entry, Field, Question, UserPage};

use super::flight_plan::FIELD;
use super::named_box::{self, EDGE, GROUND};
use crate::colours::{BLACK, CYAN, LABEL, WHITE};
use crate::place;
use crate::plan_list::BAR_COLOUR;

/// The left edge of the boxes, their width, and where their names and their letters begin.
const BOX_X: f32 = 597.8;
const BOX_WIDTH: f32 = 420.4;
const NAME_X: f32 = 626.0;
const TEXT_X: f32 = 607.0;
/// The upper edge of each box, and how high it is.
const POINT: [f32; 2] = [73.1, 135.7];
const COMMENT: [f32; 2] = [238.7, 57.3];
const PLACE: [f32; 2] = [326.3, 84.0];
const LIST: [f32; 2] = [440.0, 262.0];
/// The lines of the first box, and what stands in them.
const IDENT_Y: f32 = 104.0;
const SYMBOL: Rect = Rect::new(804.0, 98.5, 9.0, 9.0);
const TEMPORARY_Y: f32 = 145.0;
const TEMPORARY: Rect = Rect::new(601.9, 131.9, 117.0, 26.3);
const CHECK: Rect = Rect::new(865.2, 137.0, 13.7, 14.0);
const TYPE_Y: f32 = 183.5;
const RIGHT_X: f32 = 984.3;
/// The lines of the others.
const COMMENT_Y: f32 = 269.6;
const PLACE_Y: [f32; 2] = [356.0, 383.0];
const FIRST: f32 = 466.0;
const PITCH: f32 = 30.0;
/// Where the comment stands in a line of the list, and how much room it has.
const LISTED_COMMENT: [f32; 2] = [730.0, 270.0];
/// The bar beside the list: its left edge, its upper edge, its width and its height.
const BAR: [f32; 4] = [1008.5, 456.0, 5.0, 230.0];
/// The room of a letter that is being entered, and how high the ground of the cursor is.
const CELL: f32 = 13.0;
const LIT: f32 = 21.0;

const VALUE: Text = Text::new(FaceId::Regular, 15.0, CYAN);
const WORD: Text = Text::new(FaceId::Regular, 13.5, LABEL);
/// A waypoint of the crew is a small square of this colour.
const ORANGE: Rgba8 = Rgba8::rgb(240, 133, 40);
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
        named_box::draw(canvas, name, NAME_X, whole);
    }
    let lit = shown.cursor.filter(|cursor| !cursor.is_dark);
    let is_lit = |field| lit.is_some_and(|cursor| cursor.field == field);
    match shown.cursor.and_then(|cursor| cursor.entry) {
        Some(entry) => letters(canvas, entry, lit),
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
    let written = shown.point.map(|point| place::written(point.at));
    let written = written.unwrap_or_else(|| place::UNKNOWN.map(String::from));
    for (y, line) in PLACE_Y.into_iter().zip(&written) {
        canvas.text(pt(TEXT_X, y), VALUE.left(), line);
    }
    if let Some(point) = &shown.point {
        canvas.fill(SYMBOL, ORANGE);
        canvas.text(pt(TEXT_X, COMMENT_Y), VALUE.left(), point.comment.as_str());
    }
    list(canvas, shown, lit);
}

/// A name that can be chosen. Under the cursor it is dark on cyan.
fn choice(canvas: &mut Canvas<'_>, y: f32, ident: &Option<Ident>, is_lit: bool) {
    let word = ident.as_ref().map_or(NO_IDENT, |ident| ident.as_str());
    if is_lit {
        let wide = canvas.width(VALUE, word) + 4.0;
        let ground = Rect::new(TEXT_X - 2.0, y - LIT / 2.0, wide, LIT);
        canvas.fill(ground, CYAN);
    }
    let colour = if is_lit { BLACK } else { CYAN };
    canvas.text(pt(TEXT_X, y), VALUE.coloured(colour).left(), word);
}

/// The name that is being entered, letter by letter, with a dash where there is none.
fn letters(canvas: &mut Canvas<'_>, entry: Entry, lit: Option<Cursor>) {
    let mut left = TEXT_X;
    for (place, letter) in entry.letters.into_iter().enumerate() {
        let is_lit = lit.is_some() && place == entry.place;
        if is_lit {
            let ground = Rect::new(left, IDENT_Y - LIT / 2.0, CELL, LIT);
            canvas.fill(ground, CYAN);
        }
        let colour = if is_lit { BLACK } else { CYAN };
        let letter = if letter == b' ' {
            '_'
        } else {
            char::from(letter)
        };
        let style = VALUE.coloured(colour);
        let word = letter.encode_utf8(&mut [0; 4]).to_owned();
        canvas.text_within(pt(left + CELL / 2.0, IDENT_Y), style, CELL, &word);
        left += CELL;
    }
}

/// The field that says whether the waypoint goes with the power.
fn temporary(canvas: &mut Canvas<'_>, shown: &UserPage, is_lit: bool) {
    let ground = is_lit.then_some(CYAN);
    canvas.rounded(TEMPORARY, 10.0, ground, Some((1.0, EDGE)));
    let colour = if is_lit { BLACK } else { WHITE };
    let middle = pt(TEMPORARY.centre().x, TEMPORARY_Y);
    let style = WORD.coloured(colour);
    canvas.text(middle, style, "Temporary");
    canvas.frame(CHECK, 1.5, WHITE);
    if shown.point.is_some_and(|point| point.is_temporary) {
        let (left, top) = (CHECK.x, CHECK.y);
        let sign = [
            pt(left + 2.5, top + 7.0),
            pt(left + 5.5, top + 11.0),
            pt(left + 11.5, top + 2.5),
        ];
        canvas.path(&sign, 2.0, GREEN);
    }
}

fn list(canvas: &mut Canvas<'_>, shown: &UserPage, lit: Option<Cursor>) {
    let mut y = FIRST;
    for (line, point) in shown.lines.iter().flatten().enumerate() {
        let here = Field::Listed(shown.above + line);
        let is_lit = lit.is_some_and(|cursor| cursor.field == here);
        choice(canvas, y, &Some(point.ident), is_lit);
        let [x, width] = LISTED_COMMENT;
        let style = VALUE.coloured(WHITE).left();
        canvas.text_within(pt(x, y), style, width, point.comment.as_str());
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

/// The two lines of a question. That about deleting is assumed: the guide has a window for it and not
/// its words.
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
    }
}

#[cfg(test)]
mod tests;
