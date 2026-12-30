// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window of the page groups in the lower right corner: the names of the pages, and under them a tab
//! for each group.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-1-11, whose detail of the window has the
//! original size, to about a unit. How high the window stands with another number of pages is assumed: a
//! line for each.

use sim_glass::{Canvas, FaceId, LayerId, Rect, Rgba8, Text, pt};
use sim1000_avionics::multi_function_display::{MultiFunctionDisplay, PageNames};
use sim1000_avionics::pages::Group;

use crate::colours::{CYAN, IDLE};
use crate::screen::SCREEN;
use crate::softkeys;

/// The left edge. The window reaches to the right edge of the screen and down to the softkeys.
const LEFT: f32 = 769.7;
const FOOT: f32 = softkeys::FIELD.y;
/// The line over the tabs, and the middle of their letters.
const TABS: f32 = 711.0;
const TAB_Y: f32 = 724.5;
/// Where the letters of the first tab begin, and the room between two of them.
const FIRST_TAB: f32 = 784.6;
const BETWEEN: f32 = 4.5;
/// How far the sides of the open tab lie from its letters, at the line and at the foot.
const AT_LINE: [f32; 2] = [7.0, 4.5];
const AT_FOOT: [f32; 2] = [1.5, 0.0];
/// Where the names of the pages begin, the middle of the last one, and how far apart they are.
const NAME_X: f32 = 778.7;
const LAST_NAME: f32 = 698.5;
const PITCH: f32 = 20.0;
/// From the middle of the first name to the upper edge.
const HEAD: f32 = 18.5;

const NAME: Text = Text::new(FaceId::Regular, 11.5, IDLE).left();
const GROUND: Rgba8 = Rgba8::rgb(0, 0, 0);
const EDGE: Rgba8 = Rgba8::rgb(95, 95, 95);

/// The whole window with these names.
pub(super) fn field(names: &PageNames) -> Rect {
    let lines = names.iter().flatten().count().max(1);
    let top = LAST_NAME - PITCH * (lines as f32 - 1.0) - HEAD;
    Rect::new(LEFT, top, SCREEN.w - LEFT, FOOT - top)
}

/// Draws the window with these names over the page.
pub(super) fn draw(canvas: &mut Canvas<'_>, names: &PageNames, shown: &MultiFunctionDisplay) {
    let field = field(names);
    canvas.layer(LayerId::Annunciation);
    canvas.fill(field, GROUND);
    canvas.frame(field, 1.0, EDGE);
    let mut y = field.y + HEAD;
    for name in names.iter().flatten() {
        let style = NAME.coloured(colour(*name == shown.page));
        canvas.text_within(pt(NAME_X, y), style, SCREEN.w - NAME_X - 4.0, name);
        y += PITCH;
    }
    tabs(canvas, shown);
}

const fn colour(chosen: bool) -> Rgba8 {
    if chosen { CYAN } else { IDLE }
}

/// The tabs. That of the open group has sides, and the line is open over it. That of the checklists is there with them.
fn tabs(canvas: &mut Canvas<'_>, shown: &MultiFunctionDisplay) {
    let mut left = FIRST_TAB;
    let open = shown.group;
    let is_there = |group: &&Group| **group != Group::Checklists || shown.has_checklists;
    for group in Group::ALL.iter().filter(is_there) {
        let name = group.name();
        let right = left + canvas.width(NAME, name);
        canvas.text(pt(left, TAB_Y), NAME.coloured(colour(*group == open)), name);
        if *group == open {
            let [before, after] = AT_LINE;
            let [low_before, low_after] = AT_FOOT;
            let left_side = [
                pt(LEFT, TABS),
                pt(left - before, TABS),
                pt(left - low_before, FOOT),
            ];
            let right_side = [
                pt(right + low_after, FOOT),
                pt(right + after, TABS),
                pt(SCREEN.w, TABS),
            ];
            canvas.path(&left_side, 1.0, EDGE);
            canvas.path(&right_side, 1.0, EDGE);
        }
        left = right + BETWEEN;
    }
}

#[cfg(test)]
mod tests;
