// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page with the state of the units, the airframe and the databases.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-8-78, which has as many pixels as the screen has units.
//! There the lines of the databases have one more, with whose they are, before the line between two of them.

use sim_glass::{Canvas, FaceId, LayerId, Rect, Rgba8, Text, pt};
use sim1000_avionics::system_page::{
    Cursor, DatabaseLine, LINES, Shown, ShownUnit, SystemPage, airframe,
};

use super::named_box::{self, GROUND};
use super::utility;
use crate::colours::{AMBER, BLACK, GAUGE_RED, GREEN, LABEL, WHITE};
use crate::scroll_bar::{self, Bar};

/// The page.
pub(super) const FIELD: Rect = utility::FIELD;

const UNITS: Rect = Rect::new(174.0, 79.0, 447.0, 628.0);
const FRAME: Rect = Rect::new(645.0, 79.0, 353.0, 194.0);
const DATABASES: Rect = Rect::new(645.0, 303.0, 353.0, 404.0);
/// Where the names of the boxes begin.
const UNITS_NAME: f32 = 195.0;
const NAME_X: f32 = 667.0;

/// The heads of the columns, the first unit, and from one to the next.
const HEADS_Y: f32 = 104.0;
const FIRST_UNIT: f32 = 134.0;
const UNIT_PITCH: f32 = 36.0;
/// Where the name of a unit begins, the middle of its sign, and the right ends of the other two columns.
const UNIT_X: f32 = 183.0;
const SIGN_X: f32 = 341.0;
const SERIAL_END: f32 = 479.0;
const VERSION_END: f32 = 605.0;
/// Half the width and half the height of the cross, and those of the check mark.
const CROSS: [f32; 2] = [10.5, 10.5];
const CHECK: [f32; 2] = [7.0, 9.5];
const UNITS_BAR: Bar = Bar {
    x: 616.0,
    ends: [124.0, 690.0],
    thumb: [5.0, 13.0],
};

/// The first line of the airframe and of the databases, and from one line to the next.
const FIRST_OF_FRAME: f32 = 103.0;
const FIRST_OF_DATABASES: f32 = 327.0;
const PITCH: f32 = 30.0;
/// Where a label begins, and one below the name of a database, and the right end of a value.
const LABEL_X: f32 = 654.0;
const INNER_X: f32 = 684.0;
const VALUE_END: f32 = 982.0;
const DATABASES_BAR: Bar = Bar {
    x: 993.0,
    ends: [318.0, 701.0],
    thumb: [5.0, 13.0],
};
/// Half as high as the ground of the cursor, and so much wider than the words on each side.
const LIT: [f32; 2] = [3.0, 9.75];
/// The ground of the name under the cursor, which is as wide for each unit.
const LIT_UNIT: f32 = 144.0;

const HEAD: Text = Text::new(FaceId::Regular, 11.5, LABEL);
const WORD: Text = HEAD.left();
const VALUE: Text = Text::new(FaceId::Regular, 14.0, WHITE).right();
/// What nobody tells has dashes: those of a serial number, of a version, and of anything else.
const NO_SERIAL: &str = "----------";
const NO_VERSION: &str = "-----";
const NOTHING: &str = "_______";

/// Draws the page, whose box of the airframe says whether that `has_checklists`.
pub(super) fn draw(canvas: &mut Canvas<'_>, page: &SystemPage, has_checklists: bool) {
    canvas.layer(LayerId::Annunciation);
    canvas.fill(FIELD, GROUND);
    let lit = page.cursor.filter(|_| !page.is_dark);
    named_box::draw(canvas, "LRU Information", UNITS_NAME, UNITS);
    units(canvas, page, lit);
    named_box::draw(canvas, "Airframe", NAME_X, FRAME);
    for (line, (label, value)) in airframe(has_checklists).into_iter().enumerate() {
        let y = FIRST_OF_FRAME + PITCH * line as f32;
        let is_lit = lit == Some(Cursor::Airframe(line));
        word(canvas, LABEL_X, y, label, is_lit);
        canvas.text(pt(VALUE_END, y), VALUE, value.unwrap_or(NOTHING));
    }
    named_box::draw(canvas, page.owner.title(), NAME_X, DATABASES);
    databases(canvas, page, lit);
}

fn units(canvas: &mut Canvas<'_>, page: &SystemPage, lit: Option<Cursor>) {
    canvas.text(pt(SIGN_X, HEADS_Y), HEAD, "Status");
    canvas.text(pt(SERIAL_END, HEADS_Y), HEAD.right(), "Serial Number");
    canvas.text(pt(VERSION_END, HEADS_Y), HEAD.right(), "Version");
    let [above, all] = page.units_of;
    for (line, unit) in page.units.iter().enumerate() {
        let Some(ShownUnit { name, works }) = *unit else {
            break;
        };
        let y = FIRST_UNIT + UNIT_PITCH * line as f32;
        if lit == Some(Cursor::Unit(above + line)) {
            let [_, half] = LIT;
            let ground = Rect::new(UNIT_X - 1.0, y - half, LIT_UNIT, 2.0 * half);
            canvas.fill(ground, LABEL);
            canvas.text(pt(UNIT_X, y), WORD.coloured(BLACK), name);
        } else {
            canvas.text(pt(UNIT_X, y), WORD, name);
        }
        if works {
            check(canvas, y);
        } else {
            cross(canvas, y);
        }
        canvas.text(pt(SERIAL_END, y), VALUE, NO_SERIAL);
        canvas.text(pt(VERSION_END, y), VALUE, NO_VERSION);
    }
    scroll_bar::draw(canvas, &UNITS_BAR, [above, LINES, all]);
}

/// The mark of a unit that works.
fn check(canvas: &mut Canvas<'_>, y: f32) {
    let [half, high] = CHECK;
    let foot = pt(SIGN_X - half * 0.35, y + high);
    canvas.line(pt(SIGN_X - half, y + high * 0.2), foot, 2.5, GREEN);
    canvas.line(foot, pt(SIGN_X + half, y - high), 2.5, GREEN);
}

/// That of one that has failed or is not reached.
fn cross(canvas: &mut Canvas<'_>, y: f32) {
    let [half, high] = CROSS;
    for side in [-1.0, 1.0] {
        let from = pt(SIGN_X - half * side, y - high);
        let to = pt(SIGN_X + half * side, y + high);
        canvas.line(from, to, 2.5, GAUGE_RED);
    }
}

fn databases(canvas: &mut Canvas<'_>, page: &SystemPage, lit: Option<Cursor>) {
    let [above, all] = page.databases_of;
    for (line, said) in page.databases.iter().enumerate() {
        let Some(said) = said else { break };
        let y = FIRST_OF_DATABASES + PITCH * line as f32;
        let is_lit = lit == Some(Cursor::Database(above + line));
        match said {
            DatabaseLine::Head(name) => {
                if line > 0 {
                    let y = y - PITCH / 2.0;
                    canvas.line(pt(LABEL_X, y), pt(VALUE_END, y), 1.0, WHITE);
                }
                word(canvas, LABEL_X, y, name, is_lit);
            }
            DatabaseLine::Says(label, value) => {
                word(canvas, INNER_X, y, label, is_lit);
                let Shown { words, is_out } = value;
                let words = words.as_deref().unwrap_or(NOTHING);
                let colour: Rgba8 = if *is_out { AMBER } else { WHITE };
                canvas.text(pt(VALUE_END, y), VALUE.coloured(colour), words);
            }
        }
    }
    let lines = page.databases.len();
    scroll_bar::draw(canvas, &DATABASES_BAR, [above, lines, all]);
}

/// A label, dark on a light ground under the cursor.
pub(super) fn word(canvas: &mut Canvas<'_>, x: f32, y: f32, label: &str, is_lit: bool) {
    if !is_lit {
        canvas.text(pt(x, y), WORD, label);
        return;
    }
    let ([beside, half], wide) = (LIT, canvas.width(WORD, label));
    let ground = Rect::new(x - beside, y - half, wide + 2.0 * beside, 2.0 * half);
    canvas.fill(ground, LABEL);
    canvas.text(pt(x, y), WORD.coloured(BLACK), label);
}

#[cfg(test)]
mod tests;
