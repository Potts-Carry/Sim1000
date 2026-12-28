// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page menu: a window at the right with a line for each option.
//!
//! Sizes are derived: measured in 02177-03b#fig-5-7, and the foot, which is cut off there, in #fig-4-6. Both
//! figures are scaled so that the lines lie 25 units apart, as in the lists of the pages. Basis of that,
//! and of where the window stands: assumed; no original shows it on a whole screen.

use sim_glass::{Canvas, FaceId, LayerId, Rect, Rgba8, Text, pt};
use sim1000_avionics::menu::Menu;

use super::title;
use crate::colours::WHITE;
use crate::menu_options::{self, Places};
use crate::screen::SCREEN;
use crate::scroll_bar::Bar;

const WIDTH: f32 = 294.0;
const LEFT: f32 = SCREEN.w - WIDTH;
const TOP: f32 = title::FIELD.y + title::FIELD.h;
pub(super) const EDGE_WIDTH: f32 = 3.0;
const MIDDLE: f32 = LEFT + WIDTH / 2.0;
/// The middle of the heading, the upper edge of the list, and the middle of its first line.
const HEAD: f32 = TOP + 24.0;
const LIST: f32 = TOP + 48.0;
const FIRST: f32 = TOP + 69.5;
const PITCH: f32 = 25.0;
/// The list from its left edge, its width, and where its letters and its name begin.
const LIST_X: f32 = LEFT + 17.0;
const LIST_WIDTH: f32 = 266.0;
const OPTION_X: f32 = LEFT + 22.0;
const NAME_X: f32 = LEFT + 35.0;
/// From the middle of the last line to the foot of the list, and from there to the two lines of the hint
/// and to the foot of the window with them and without.
const BELOW_LAST: f32 = 15.5;
const HINT: [(f32, &str); 2] = [
    (29.0, "Press the FMS CRSR knob to return"),
    (53.0, "to base page"),
];
const FOOT: f32 = 94.0;
const FOOT_WITHOUT: f32 = 26.0;
/// The ground of the line that is highlighted, which leaves room for the scroll bar where there is one. How
/// far that leaves is derived: 02177-03b#fig-5-62.
const CHOSEN: [f32; 3] = [LEFT + 21.0, 255.0, 19.5];
const BESIDE_BAR: f32 = 251.0;
/// As many lines as there is room for above the softkeys.
const LINES: usize = 15;
const PLACES: Places = Places {
    left: OPTION_X,
    first: FIRST,
    pitch: PITCH,
    lit: CHOSEN,
    lines: LINES,
    letters: OPTION,
    bar: Bar {
        x: LEFT + 277.5,
        ends: [LIST + 14.0, FIRST + PITCH * 14.0 + 8.0],
        thumb: [3.0, 13.0],
    },
};

pub(crate) const GROUND: Rgba8 = Rgba8::rgb(74, 78, 79);
pub(crate) const EDGE: Rgba8 = Rgba8::rgb(185, 192, 195);
const LIST_GROUND: Rgba8 = Rgba8::rgb(38, 42, 45);
pub(super) const LIST_EDGE: Rgba8 = Rgba8::rgb(120, 146, 160);

const WORDS: Text = Text::new(FaceId::Regular, 12.0, WHITE);
const OPTION: Text = WORDS.left();
const SMALL: Text = Text::new(FaceId::Regular, 11.0, WHITE);

/// Where the options of this menu stand.
fn places(menu: &Menu) -> Places {
    let mut places = PLACES;
    if menu.options().count() > LINES {
        let [left, _, high] = CHOSEN;
        places.lit = [left, BESIDE_BAR, high];
    }
    places
}

/// The foot of the list.
fn list_foot(menu: &Menu) -> f32 {
    let lines = PLACES.shown(menu).max(1);
    FIRST + PITCH * (lines as f32 - 1.0) + BELOW_LAST
}

/// The whole window.
pub(super) fn field(menu: &Menu) -> Rect {
    let below = if menu.options().next().is_some() {
        FOOT
    } else {
        FOOT_WITHOUT
    };
    Rect::new(LEFT, TOP, WIDTH, list_foot(menu) + below - TOP)
}

/// Draws the menu over the page.
pub(super) fn draw(canvas: &mut Canvas<'_>, menu: &Menu) {
    canvas.layer(LayerId::Annunciation);
    let inset = EDGE_WIDTH / 2.0;
    let whole = field(menu);
    let edge = Rect::new(
        whole.x + inset,
        whole.y + inset,
        whole.w - EDGE_WIDTH,
        whole.h - EDGE_WIDTH,
    );
    canvas.rounded(edge, 5.0, Some(GROUND), Some((EDGE_WIDTH, EDGE)));
    canvas.text(pt(MIDDLE, HEAD), SMALL, "Page Menu");
    let foot = list_foot(menu);
    let list = Rect::new(LIST_X, LIST, LIST_WIDTH, foot - LIST);
    canvas.rounded(list, 5.0, Some(LIST_GROUND), Some((1.0, LIST_EDGE)));
    let name = canvas.width(SMALL, "Options");
    canvas.fill(
        Rect::new(NAME_X - 3.0, LIST - 7.0, name + 6.0, 14.0),
        GROUND,
    );
    canvas.text(pt(NAME_X, LIST), SMALL.left(), "Options");
    if menu.options().next().is_none() {
        canvas.text(pt(MIDDLE, FIRST), WORDS, "No Options");
        return;
    }
    menu_options::draw(canvas, &places(menu), menu);
    for (down, words) in HINT {
        canvas.text_within(pt(MIDDLE, foot + down), WORDS, WIDTH - 12.0, words);
    }
}

#[cfg(test)]
mod tests;
