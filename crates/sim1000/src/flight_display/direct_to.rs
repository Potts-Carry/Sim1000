// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window of the direct course in the lower right corner.
//!
//! Its places and sizes are derived: measured in 02177-03b#fig-5-39, which has as many pixels as the window has
//! units.

use sim_glass::{Canvas, FaceId, Point, Rect, Text, pt};
use sim1000_avionics::direct_to::{DirectWindow, Over};
use sim1000_avionics::plan_work::PlanWindow;
use sim1000_avionics::setup::Units;

use super::corner::{self, EDGE_WIDTH, FIELD};
use super::{menu, plan_window};
use crate::colours::WHITE;
use crate::direct_to::{self, Places, TITLE};
use crate::entry::LARGE_ROOM;
use crate::plan_window::{self as waypoint_fields, VALUE};
use crate::submenu;

const LEFT: f32 = FIELD.x + 8.5;
const SMALL: Text = Text::new(FaceId::Regular, 12.0, WHITE);
/// The middle of the lines with the altitude, the bearing and the course, and the rules above the first two.
const ALTITUDE: f32 = FIELD.y + 124.0;
const BEARING: f32 = FIELD.y + 153.0;
const COURSE: f32 = FIELD.y + 181.5;
const RULES: [f32; 2] = [FIELD.y + 105.0, FIELD.y + 136.0];
const SECOND: f32 = FIELD.x + 167.0;
const PLACES: Places = Places {
    waypoint: waypoint_fields::Places {
        left: LEFT,
        ident: FIELD.y + 36.0,
        whole: 90.0,
        name: Some(([LEFT, FIELD.y + 64.0], FIELD.w - 17.0)),
        city: Some(([FIELD.x + 131.5, FIELD.y + 36.0], FIELD.w - 140.0)),
        sign: pt(FIELD.x + 111.5, FIELD.y + 36.5),
        letters: (VALUE, LARGE_ROOM),
    },
    names: &[
        (at(LEFT, ALTITUDE), "ALT"),
        (at(SECOND, ALTITUDE), "Offset"),
        (at(LEFT, BEARING), "BRG"),
        (at(SECOND, BEARING), "DIS"),
        (at(LEFT, COURSE), "CRS"),
    ],
    altitude: pt(FIELD.x + 44.0, ALTITUDE - 1.0),
    offset: pt(FIELD.x + 244.0, ALTITUDE - 1.0),
    way: [
        pt(FIELD.x + 46.0, BEARING - 1.0),
        pt(FIELD.x + 219.5, BEARING - 1.0),
    ],
    course: pt(FIELD.x + 46.0, COURSE - 1.0),
    buttons: [
        Rect::new(FIELD.x + 8.0, FIELD.y + 193.0, 97.0, 25.0),
        Rect::new(FIELD.x + 234.0, FIELD.y + 193.0, 63.0, 25.0),
    ],
    value: VALUE,
    small: SMALL,
    button: Text::new(FaceId::Regular, 15.0, WHITE),
};

/// Names stand on the line of the values, of which the letters are larger.
const fn at(x: f32, y: f32) -> Point {
    pt(x, y + 0.5)
}

/// Draws the window, or what stands over it.
pub(super) fn draw(canvas: &mut Canvas<'_>, window: &DirectWindow, units: Units) {
    if let Some(open) = &window.menu {
        menu::draw(canvas, open);
        return;
    }
    if let Some(Over::Duplicates(all)) = &window.over {
        plan_window::alike(canvas, all, window.way, units);
        return;
    }
    corner::draw(canvas, TITLE);
    for y in RULES {
        let rule = Rect::new(FIELD.x + EDGE_WIDTH, y, FIELD.w - 2.0 * EDGE_WIDTH, 1.0);
        canvas.fill(rule, WHITE);
    }
    direct_to::draw(canvas, &PLACES, window, units.north);
    if let Some(lists) = &window.lists {
        submenu::draw(canvas, plan_window::LISTS, lists);
    }
    if let Some(Over::Fault(why)) = window.over {
        waypoint_fields::said(canvas, plan_window::ASKED, &PlanWindow::Fault(why));
    }
}

#[cfg(test)]
mod tests;
