// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The menu of the window at the lower right: of the references, or of the flight plan.
//!
//! Places, sizes and the ground are derived: measured in 02177-03b#fig-2-7, to about half a unit. That it
//! stands in the lower right corner in the place of the window is assumed: the figure shows it alone. So is that
//! the longer menu of the flight plan has the same size and scrolls: no figure shows it on this display.

use sim_glass::{Canvas, FaceId, LayerId, Rect, Rgba8, Text, pt};
use sim1000_avionics::menu::Menu;

use crate::colours::{LABEL, WHITE};
use crate::flight_display::corner;
use crate::menu_options::{self, Places};
use crate::scroll_bar::Bar;

const WIDTH: f32 = 296.0;
const HEIGHT: f32 = 191.0;
/// The whole menu, with its right and its lower edge where the window has them.
const FIELD: Rect = Rect::new(
    corner::FIELD.x + corner::FIELD.w - WIDTH,
    corner::FIELD.y + corner::FIELD.h - HEIGHT,
    WIDTH,
    HEIGHT,
);
/// The middle of the title, and the frame about the options with its name.
const TITLE: f32 = FIELD.y + 31.0;
const LIST: Rect = Rect::new(FIELD.x + 18.5, FIELD.y + 59.5, 255.5, 101.0);
const NAME: f32 = FIELD.x + 41.0;
/// Where the options begin, the middle of the first one, and from one to the next.
const OPTION: f32 = FIELD.x + 26.0;
const FIRST: f32 = FIELD.y + 84.0;
const PITCH: f32 = 30.5;
/// The ground under the option that is highlighted: where it begins and its width and height.
const CHOSEN: [f32; 3] = [FIELD.x + 21.0, 239.0, 20.0];

const GROUND: Rgba8 = Rgba8::rgb(72, 76, 76);
const EDGE: Rgba8 = Rgba8::rgb(185, 188, 190);
const LIST_GROUND: Rgba8 = Rgba8::rgb(38, 42, 43);
const LIST_EDGE: Rgba8 = Rgba8::rgb(120, 146, 160);
const WORDS: Text = Text::new(FaceId::Regular, 12.0, WHITE);
const PLACES: Places = Places {
    left: OPTION,
    first: FIRST,
    pitch: PITCH,
    lit: CHOSEN,
    lines: 3,
    letters: Text::new(FaceId::Regular, 13.0, WHITE).left(),
    bar: Bar {
        x: FIELD.x + 267.0,
        ends: [LIST.y + 14.0, LIST.y + LIST.h - 12.0],
        thumb: [5.0, 13.0],
    },
};

/// Draws the menu.
pub(super) fn draw(canvas: &mut Canvas<'_>, menu: &Menu) {
    canvas.layer(LayerId::Annunciation);
    let wide = corner::EDGE_WIDTH;
    let edge = Rect::new(
        FIELD.x + wide / 2.0,
        FIELD.y + wide / 2.0,
        FIELD.w - wide,
        FIELD.h - wide,
    );
    canvas.rounded(edge, 5.0, Some(GROUND), Some((wide, EDGE)));
    canvas.text(
        pt(FIELD.centre().x, TITLE),
        WORDS.coloured(LABEL),
        "Page Menu",
    );
    canvas.rounded(LIST, 6.0, Some(LIST_GROUND), Some((1.0, LIST_EDGE)));
    let name = canvas.width(WORDS, "Options");
    canvas.fill(
        Rect::new(NAME - 3.0, LIST.y - 8.0, name + 6.0, 16.0),
        GROUND,
    );
    canvas.text(pt(NAME, LIST.y), WORDS.left(), "Options");
    menu_options::draw(canvas, &PLACES, menu);
}

#[cfg(test)]
mod tests;
