// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window of the flight plan, and what the crew enters or is asked there.
//!
//! The lines of the waypoint are derived: measured in 02177-03b#fig-5-39, which has the window of the direct-to
//! and as many pixels as the window has units. Where the latitude and the longitude stand is assumed, and so is all
//! of the window with the waypoints of one name, which the guide shows on the other display only.

use sim_glass::{Canvas, FaceId, Point, Rect, Text, pt};
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::flight_display::PLAN_LINES;
use sim1000_avionics::navigation_status::Ahead;
use sim1000_avionics::plan_list::PlanList;
use sim1000_avionics::plan_work::PlanWindow;
use sim1000_avionics::setup::Units;
use sim1000_avionics::waypoint::Duplicates;

use super::corner::{self, EDGE_WIDTH, FIELD};
use super::{flight_plan, menu};
use crate::colours::WHITE;
use crate::plan_window::{self, DUPLICATES, Lines, Places, TITLE, VALUE};
use crate::{entry, place, question, submenu};

const RULE: f32 = FIELD.y + 105.0;
const ALIKE_RULE: f32 = FIELD.y + 126.0;
const PLACES: Places = Places {
    left: FIELD.x + 8.5,
    ident: FIELD.y + 36.0,
    whole: 90.0,
    name: Some(([FIELD.x + 8.5, FIELD.y + 64.0], FIELD.w - 17.0)),
    city: Some(([FIELD.x + 8.5, FIELD.y + 92.0], FIELD.w - 17.0)),
    sign: pt(FIELD.x + 111.0, FIELD.y + 36.0),
    letters: (VALUE, entry::LARGE_ROOM),
};
/// Where the lists of waypoints stand, below the identifier and at the right. Assumed.
pub(super) const LISTS: Point = pt(
    FIELD.x + FIELD.w - submenu::SIZE[0],
    FIELD.y + FIELD.h - submenu::SIZE[1],
);
/// The middle of the lines with the latitude and the longitude.
const AT: [f32; 2] = [FIELD.y + 124.0, FIELD.y + 152.0];
pub(super) const ASKED: Rect = Rect::new(
    FIELD.x + 8.0,
    FIELD.y + 68.0,
    FIELD.w - 16.0,
    question::HIGH,
);

const ALIKE_LETTERS: Text = Text::new(FaceId::Regular, 12.0, WHITE);
const ALIKE: Lines = Lines {
    first: FIELD.y + 57.0,
    pitch: 19.0,
    kind: FIELD.x + 8.5,
    sign: FIELD.x + 60.0,
    region: FIELD.x + 86.0,
    lit: [150.0, 17.0],
    letters: ALIKE_LETTERS,
    told: [
        pt(FIELD.x + 8.5, FIELD.y + 138.0),
        pt(FIELD.x + 8.5, FIELD.y + 155.0),
        pt(FIELD.x + 8.5, FIELD.y + 172.0),
        pt(FIELD.x + 8.5, FIELD.y + 189.0),
    ],
    way: [
        pt(FIELD.x + 200.0, FIELD.y + 172.0),
        pt(FIELD.x + 200.0, FIELD.y + 189.0),
    ],
    unit: ALIKE_LETTERS.sized(8.5),
};
const FOOT: Text = ALIKE_LETTERS.sized(9.0);

/// Draws a line across the window.
fn rule(canvas: &mut Canvas<'_>, y: f32) {
    let rule = Rect::new(FIELD.x + EDGE_WIDTH, y, FIELD.w - 2.0 * EDGE_WIDTH, 1.0);
    canvas.fill(rule, WHITE);
}

/// Draws the window with the waypoints of one name.
pub(super) fn alike(canvas: &mut Canvas<'_>, all: &Duplicates, way: Placed<Ahead>, units: Units) {
    corner::draw(canvas, DUPLICATES);
    let ident = pt(PLACES.left, PLACES.ident);
    canvas.text(ident, ALIKE_LETTERS.left(), &all.ident);
    rule(canvas, ALIKE_RULE);
    plan_window::duplicates(canvas, &ALIKE, all, way, units);
    let foot = pt(FIELD.centre().x, FIELD.y + 208.0);
    let words = "Press \"ENT\" to select duplicate or \"CLR\" to cancel";
    canvas.text_within(foot, FOOT, FIELD.w - 14.0, words);
}

/// Draws the plan, with what is asked or said over it. The entry of a waypoint takes its place.
pub(super) fn draw(canvas: &mut Canvas<'_>, plan: &PlanList<PLAN_LINES>, units: Units) {
    if let Some(open) = &plan.menu {
        menu::draw(canvas, open);
        return;
    }
    match &plan.window {
        Some(PlanWindow::Entry {
            search,
            is_dark,
            found,
            way: _,
            lists,
        }) => {
            corner::draw(canvas, TITLE);
            rule(canvas, RULE);
            let found = found.as_ref().map(|found| &found.waypoint);
            let is_dark = *is_dark || lists.is_some();
            plan_window::waypoint(canvas, &PLACES, search, is_dark, found);
            if let Some(found) = found {
                let ends = AT.map(|y| pt(PLACES.left, y));
                place::draw(canvas, ends, VALUE, (Some(found.at), units.position));
            }
            if let Some(lists) = lists {
                submenu::draw(canvas, LISTS, lists);
            }
        }
        Some(PlanWindow::Duplicates { all, way }) => alike(canvas, all, *way, units),
        window => {
            flight_plan::draw(canvas, plan, units.north);
            if let Some(window) = window {
                plan_window::said(canvas, ASKED, window);
            }
        }
    }
}
