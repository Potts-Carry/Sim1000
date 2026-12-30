// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the multi-function display shows when it gets its power, until the crew has read it.
//!
//! Places, sizes and colours are derived: measured in 02177-03b#fig-8-72. The signs are drawn for this page after what
//! stands for each database there, and the picture is a plain horizon.

use sim_glass::{Canvas, FaceId, LayerId, Rect, Rgba8, Text, pt};
use sim1000_avionics::deck::start_page::{Line, StartPage};
use sim1000_avionics::system_page::About;

use crate::colours::{AMBER, WHITE};
use crate::screen::SCREEN;
use crate::signs;

/// The whole screen.
pub(crate) const FIELD: Rect = SCREEN;

const GROUND: Rgba8 = Rgba8::rgb(38, 42, 45);
/// The name of the program.
const NAME: &str = "Sim1000";
const NAME_AT: [f32; 2] = [26.0, 53.0];
const NAME_HIGH: f32 = 38.0;

/// The picture, and from where on it is the ground.
const PICTURE: Rect = Rect::new(47.0, 96.0, 580.0, 580.0);
const HORIZON: f32 = 434.0;
const SKY: [Rgba8; 2] = [Rgba8::rgb(57, 61, 64), Rgba8::rgb(80, 82, 84)];
const EARTH: [Rgba8; 2] = [Rgba8::rgb(64, 68, 70), Rgba8::rgb(50, 54, 57)];
/// The middle of the type of the aircraft, how high its letters are, and the line under it.
const TYPE_Y: f32 = 288.0;
const TYPE_HIGH: f32 = 38.0;
const LINE_Y: f32 = 316.0;
/// What the page says of an aircraft that is kept away from its limits.
const PROTECTED: [(&str, f32); 2] = [
    ("With Electronic Stability and Protection System", 360.0),
    ("ESP", 389.0),
];
const BLUE: Rgba8 = Rgba8::rgb(109, 178, 220);
const PROTECTED_HIGH: f32 = 15.5;

/// The first line, and from one to the next.
const TITLE_Y: f32 = 54.0;
const PITCH: f32 = 56.0;
/// From the title down to what is said.
const BELOW: f32 = 23.5;
const SIGN_X: f32 = 691.5;
const TITLE_X: f32 = 714.5;
const SAYS_X: f32 = 724.5;
/// The branch that leads from the sign to what is said: where it begins, and its colour.
const BRANCH: [f32; 2] = [691.0, 17.0];
const BRANCH_ENDS: f32 = 715.0;
const BRANCH_GREY: Rgba8 = Rgba8::rgb(150, 150, 150);
const TITLE_HIGH: f32 = 11.5;
const SAYS_HIGH: f32 = 14.0;
/// The most room that there is for the words.
const ENDS: f32 = 1018.0;

/// What the page is for, at the foot on the left.
const REMARK: [(&str, f32); 2] = [
    (
        "All map and terrain data provided is only to be used",
        704.0,
    ),
    (
        "as a general reference to aid in situational awareness.",
        717.5,
    ),
];
const REMARK_X: f32 = 21.0;
const REMARK_HIGH: f32 = 8.0;
/// How it goes on, on the right.
const GO_ON: &str = "Press ENT or rightmost softkey to continue";
const GO_ON_AT: [f32; 2] = [1004.0, 741.0];
const GO_ON_HIGH: f32 = 14.0;

const fn letters(high: f32, colour: Rgba8) -> Text {
    Text::new(FaceId::Regular, high, colour)
}

/// Draws the page.
pub(crate) fn draw(canvas: &mut Canvas<'_>, page: &StartPage) {
    canvas.layer(LayerId::Background);
    canvas.fill(FIELD, GROUND);
    picture(canvas, page.is_protected);
    canvas.layer(LayerId::Annunciation);
    let [x, y] = NAME_AT;
    canvas.text(pt(x, y), letters(NAME_HIGH, WHITE).left(), NAME);
    for (place, line) in page.lines.iter().enumerate() {
        say(canvas, TITLE_Y + PITCH * place as f32, line);
    }
    for (words, y) in REMARK {
        canvas.text(pt(REMARK_X, y), letters(REMARK_HIGH, WHITE).left(), words);
    }
    let [x, y] = GO_ON_AT;
    canvas.text(pt(x, y), letters(GO_ON_HIGH, WHITE).right(), GO_ON);
}

/// The aircraft before a horizon.
fn picture(canvas: &mut Canvas<'_>, is_protected: bool) {
    let Rect { x, y, w, .. } = PICTURE;
    let ([high, low], [near, far]) = (SKY, EARTH);
    canvas.shade(Rect::new(x, y, w, HORIZON - y), high, low);
    let deep = PICTURE.bottom() - HORIZON;
    canvas.shade(Rect::new(x, HORIZON, w, deep), near, far);
    let middle = x + w / 2.0;
    let name = letters(TYPE_HIGH, WHITE);
    let title = About::Aircraft.title();
    canvas.text(pt(middle, TYPE_Y), name, title);
    let half = canvas.width(name, title) / 2.0;
    let ends = [middle - half, middle + half].map(|x| pt(x, LINE_Y));
    canvas.line(ends[0], ends[1], 3.0, WHITE);
    if is_protected {
        for (words, y) in PROTECTED {
            canvas.text(pt(middle, y), letters(PROTECTED_HIGH, BLUE), words);
        }
    }
}

/// One thing: its sign, its title at `y`, and below it what is said.
fn say(canvas: &mut Canvas<'_>, y: f32, line: &Line) {
    signs::draw(canvas, pt(SIGN_X, y - 3.0), line.about);
    let colour = if line.is_out { AMBER } else { WHITE };
    let title = letters(TITLE_HIGH, colour).left();
    canvas.text(pt(TITLE_X, y), title, line.about.title());
    let ([x, from], below) = (BRANCH, y + BELOW);
    let corner = pt(x, below);
    canvas.line(pt(x, y + from), corner, 1.0, BRANCH_GREY);
    canvas.line(corner, pt(BRANCH_ENDS, below), 1.0, BRANCH_GREY);
    let says = letters(SAYS_HIGH, colour).left();
    // The name of a file can be longer than there is room for.
    let window = Rect::new(SAYS_X, below - PITCH / 2.0, ENDS - SAYS_X, PITCH);
    canvas.clipped(window, |canvas| {
        canvas.text(pt(SAYS_X, below), says, &line.says);
    });
}

#[cfg(test)]
mod tests;
