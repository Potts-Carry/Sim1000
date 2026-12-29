// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window with the active flight plan, at the lower right.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-5-40, which has as many pixels as the window has
//! units.

use sim_glass::{Canvas, FaceId, Rect, Text, pt};
use sim1000_avionics::flight_display::PLAN_LINES;
use sim1000_avionics::plan_list::PlanList;
use sim1000_avionics::setup::North;

use super::corner::{self, EDGE_WIDTH, FIELD};
use crate::colours::{CYAN, WHITE};
use crate::plan_list::{self, Places};
use crate::scroll_bar::Bar;

/// The line below the name of the plan.
const RULE: f32 = FIELD.y + 50.0;
/// The names of the two columns: their middle, and how far down.
const DTK_X: f32 = FIELD.x + 187.0;
const DIS_X: f32 = FIELD.x + 267.0;
const NAMES: f32 = FIELD.y + 61.5;

const LARGE: Text = Text::new(FaceId::Regular, 15.0, CYAN).left();
const VALUE: Text = Text::new(FaceId::Regular, 12.5, WHITE);

const PLACES: Places = Places {
    name: [FIELD.x + 43.0, FIELD.y + 37.0],
    first: FIELD.y + 81.0,
    pitch: 29.0,
    heading: [FIELD.x + 19.0, 269.5],
    point: FIELD.x + 30.0,
    course: FIELD.x + 213.0,
    distance: FIELD.x + 289.5,
    altitude: None,
    bracket: [FIELD.x + 3.0, 5.0, FIELD.x + 19.0],
    head: [FIELD.x + 12.0, 6.5],
    bar: Bar {
        x: FIELD.x + 294.5,
        ends: [FIELD.y + 74.0, FIELD.y + 205.0],
        thumb: [5.0, 13.0],
    },
    names: LARGE,
    values: VALUE,
    units: VALUE.sized(9.5),
};

/// Draws the window over the display.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &PlanList<PLAN_LINES>, north: North) {
    corner::draw(canvas, "Flight Plan");
    let rule = Rect::new(FIELD.x + EDGE_WIDTH, RULE, FIELD.w - 2.0 * EDGE_WIDTH, 1.0);
    canvas.fill(rule, WHITE);
    canvas.text(pt(DTK_X, NAMES), VALUE, "DTK");
    canvas.text(pt(DIS_X, NAMES), VALUE, "DIS");
    plan_list::draw(canvas, &PLACES, shown, north);
}

#[cfg(test)]
pub(crate) mod tests;
