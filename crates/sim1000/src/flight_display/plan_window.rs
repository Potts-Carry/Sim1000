// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window of the flight plan, and what the crew enters or is asked there.
//!
//! The lines of the waypoint are derived: measured in 02177-03b#fig-5-39, which has the window of the direct-to
//! and as many pixels as the window has units. Where the latitude and the longitude stand is assumed.

use sim_glass::{Canvas, Rect, pt};
use sim1000_avionics::flight_display::PLAN_LINES;
use sim1000_avionics::plan_list::PlanList;
use sim1000_avionics::plan_work::PlanWindow;

use super::corner::{self, EDGE_WIDTH, FIELD};
use super::{flight_plan, menu};
use crate::colours::WHITE;
use crate::plan_window::{self, Places, TITLE, VALUE};
use crate::{entry, place, question};

const RULE: f32 = FIELD.y + 105.0;
const PLACES: Places = Places {
    left: FIELD.x + 8.5,
    width: FIELD.w - 17.0,
    lines: [FIELD.y + 36.0, FIELD.y + 64.0],
    sign: pt(FIELD.x + 111.0, FIELD.y + 36.0),
    letters: (VALUE, entry::LARGE_ROOM),
};
/// The middle of the lines with the latitude and the longitude.
const AT: [f32; 2] = [FIELD.y + 124.0, FIELD.y + 152.0];
const ASKED: Rect = Rect::new(
    FIELD.x + 8.0,
    FIELD.y + 68.0,
    FIELD.w - 16.0,
    question::HIGH,
);

/// Draws the plan, with what is asked or said over it. The entry of a waypoint takes its place.
pub(super) fn draw(canvas: &mut Canvas<'_>, plan: &PlanList<PLAN_LINES>) {
    if let Some(open) = &plan.menu {
        menu::draw(canvas, open);
        return;
    }
    let Some(PlanWindow::Entry {
        entry,
        is_dark,
        point,
        way: _,
    }) = &plan.window
    else {
        flight_plan::draw(canvas, plan);
        if let Some(window) = &plan.window {
            plan_window::said(canvas, ASKED, window);
        }
        return;
    };
    corner::draw(canvas, TITLE);
    let rule = Rect::new(FIELD.x + EDGE_WIDTH, RULE, FIELD.w - 2.0 * EDGE_WIDTH, 1.0);
    canvas.fill(rule, WHITE);
    plan_window::waypoint(canvas, &PLACES, *entry, *is_dark, point.as_ref());
    if let Some(point) = point {
        let ends = AT.map(|y| pt(PLACES.left, y));
        place::draw(canvas, ends, VALUE, Some(point.at));
    }
}
