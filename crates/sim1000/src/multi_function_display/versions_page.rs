// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page with the version of each database.
//!
//! Places and sizes are derived: measured in figure B-1 of
//! 02177-03b#updating-databases-with-sd-card-or-wireless-transceiver-card, which has the pixels of the screen.

use sim_glass::{Canvas, FaceId, LayerId, Rect, Rgba8, Text, pt};
use sim1000_avionics::system_page::versions::{
    Aboard, Details, LISTED, NOT_AVAILABLE, State, VersionsPage,
};

use super::named_box::{self, GROUND};
use super::{system_page, utility, waypoint_window};
use crate::colours::{AMBER, LABEL, WHITE};
use crate::signs;

/// The page.
pub(super) const FIELD: Rect = utility::FIELD;

const STATUS: Rect = Rect::new(166.0, 82.0, 839.0, 104.0);
const LIST: Rect = Rect::new(167.0, 208.0, 839.0, 493.0);
/// Where the names of the boxes begin, and the two lines of the upper one.
const NAME_X: f32 = 188.0;
const LABEL_X: f32 = 176.0;
const SAYS_X: f32 = 355.0;
const STATUS_Y: f32 = 106.0;
const UPDATE_Y: f32 = 136.0;

/// The heads of the two columns, and their middles.
const HEADS_Y: f32 = 236.0;
const HEADS: [(&str, f32); 2] = [("Standby (Effective)", 587.0), ("Active (Expires)", 872.0)];
/// The line below the first database, from one to the next, and its ends.
const FIRST_LINE: f32 = 300.0;
const PITCH: f32 = 55.0;
const LINE: [f32; 2] = [178.0, 1000.0];
/// From that line up to the sign, the name, the number and the day.
const SIGN: [f32; 2] = [194.0, 27.0];
const NAME: [f32; 2] = [219.0, 32.0];
const NUMBER_UP: f32 = 37.0;
const DAY_UP: f32 = 14.0;

const HEAD: Text = Text::new(FaceId::Regular, 11.5, LABEL);
const SAYS: Text = Text::new(FaceId::Regular, 14.0, WHITE);
const DAY: Text = Text::new(FaceId::Regular, 11.5, WHITE);

/// The window with what is said of one database, the first line in it, and from one to the next.
const WINDOW: Rect = Rect::new(406.0, 290.0, 360.0, 200.0);
const WINDOW_NAME_Y: f32 = 316.0;
const WINDOW_FIRST: f32 = 356.0;
const WINDOW_PITCH: f32 = 30.0;
/// What stands for what nobody tells.
const NOTHING: &str = "_______";

/// Draws the page.
pub(super) fn draw(canvas: &mut Canvas<'_>, page: &VersionsPage) {
    canvas.layer(LayerId::Annunciation);
    canvas.fill(FIELD, GROUND);
    status(canvas, page.state);
    named_box::draw(canvas, "System Databases", NAME_X, LIST);
    for (head, x) in HEADS {
        canvas.text(pt(x, HEADS_Y), HEAD, head);
    }
    let lit = page.cursor.filter(|_| !page.is_dark);
    for (place, (about, active)) in LISTED.into_iter().zip(&page.active).enumerate() {
        let y = FIRST_LINE + PITCH * place as f32;
        let [x, up] = SIGN;
        signs::draw(canvas, pt(x, y - up), about);
        let [x, up] = NAME;
        system_page::word(canvas, x, y - up, about.name(), lit == Some(place));
        let [standby, active_x] = HEADS.map(|(_, x)| x);
        copy(canvas, [standby, y], None);
        copy(canvas, [active_x, y], active.as_ref());
        let [from, to] = LINE;
        canvas.line(pt(from, y), pt(to, y), 1.0, WHITE);
    }
    if let Some(details) = &page.details {
        window(canvas, details);
    }
}

fn status(canvas: &mut Canvas<'_>, state: State) {
    named_box::draw(canvas, "Status", NAME_X, STATUS);
    let (says, colour) = match state {
        State::None => (NOT_AVAILABLE, WHITE),
        State::Good => ("OK", WHITE),
        State::Out => ("Database Out of Date", AMBER),
    };
    let lines = [
        ("Databases", says, colour, STATUS_Y),
        ("Database Update", "No update in progress", WHITE, UPDATE_Y),
    ];
    for (label, says, colour, y) in lines {
        canvas.text(pt(LABEL_X, y), HEAD.left(), label);
        canvas.text(pt(SAYS_X, y), SAYS.left().coloured(colour), says);
    }
}

/// A copy of a database in its column, above the line at the end of `at`.
fn copy(canvas: &mut Canvas<'_>, [x, y]: [f32; 2], copy: Option<&Aboard>) {
    let Some(copy) = copy else {
        let middle = y - (NUMBER_UP + DAY_UP) / 2.0;
        canvas.text(pt(x, middle), DAY, NOT_AVAILABLE);
        return;
    };
    canvas.text(pt(x, y - NUMBER_UP), SAYS, &copy.number);
    let colour: Rgba8 = if copy.is_out { AMBER } else { WHITE };
    canvas.text(pt(x, y - DAY_UP), DAY.coloured(colour), &copy.day);
}

fn window(canvas: &mut Canvas<'_>, details: &Details) {
    waypoint_window::ground(canvas, WINDOW);
    let middle = WINDOW.x + WINDOW.w / 2.0;
    let name = details.about.name();
    canvas.text(pt(middle, WINDOW_NAME_Y), SAYS, name);
    for (line, (label, value)) in details.lines.iter().enumerate() {
        let y = WINDOW_FIRST + WINDOW_PITCH * line as f32;
        canvas.text(pt(WINDOW.x + 20.0, y), HEAD.left(), label);
        let colour: Rgba8 = if value.is_out { AMBER } else { WHITE };
        let words = value.words.as_deref().unwrap_or(NOTHING);
        let style = SAYS.right().coloured(colour);
        canvas.text(pt(WINDOW.right() - 20.0, y), style, words);
    }
}

#[cfg(test)]
mod tests;
