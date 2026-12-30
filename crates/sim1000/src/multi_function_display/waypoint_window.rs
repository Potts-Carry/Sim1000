// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window in which a waypoint of the flight plan is entered.
//!
//! Its places and sizes are derived: measured in the figure of 02177-03b#s5-3, which has the original size, to
//! about a unit. The figure is cut off below its last line; that the window goes on to the foot of the page is
//! derived from 02177-03b#fig-5-38, which has that of the direct-to. The window with the waypoints of one name is
//! measured in 02177-03b#fig-5-24, made as much larger as the one beside it is smaller there than in that figure.
//! That it stands in the middle of the page is assumed.

use avionics_base::earth::LatLon;
use sim_glass::{Canvas, FaceId, LayerId, Point, Rect, Text, pt};
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::map::Layers;
use sim1000_avionics::navigation_status::Ahead;
use sim1000_avionics::plan_work::PlanWindow;
use sim1000_avionics::setup::Units;
use sim1000_avionics::waypoint::Duplicates;

use super::menu::{EDGE, EDGE_WIDTH, GROUND};
use super::named_box::{self, Look};
use crate::colours::{CYAN, LABEL, WHITE};
use crate::entry;
use crate::plan_window::{self, DUPLICATES, Lines, Places, TITLE};
use crate::{map, place, question, submenu};

/// The window with the waypoint, and what is asked or said over the page.
pub(super) const WINDOW: Rect = Rect::new(731.0, 58.0, 293.0, 680.0);
pub(super) const ASKED: Rect = Rect::new(640.0, 330.0, 334.0, question::HIGH);
const TITLE_AT: Point = pt(WINDOW.x + 146.0, WINDOW.y + 16.0);
/// The boxes, all of one width, and where their names begin.
const NAME_X: f32 = WINDOW.x + 33.5;
const BOX_X: f32 = WINDOW.x + 15.5;
const WIDE: f32 = 256.0;
const IDENT: Rect = Rect::new(BOX_X, WINDOW.y + 36.5, WIDE, 87.0);
const MAP: Rect = Rect::new(BOX_X, WINDOW.y + 143.5, WIDE, 304.0);
const LOCATION: Rect = Rect::new(BOX_X, WINDOW.y + 467.5, WIDE, 79.0);
const FOOT: Point = pt(WINDOW.x + 143.5, WINDOW.y + 571.5);
const PLACES: Places = Places {
    left: WINDOW.x + 21.0,
    ident: WINDOW.y + 56.0,
    whole: 76.0,
    name: Some(([WINDOW.x + 21.0, WINDOW.y + 80.5], 246.0)),
    city: Some(([WINDOW.x + 21.0, WINDOW.y + 105.0], 246.0)),
    sign: pt(WINDOW.x + 230.0, WINDOW.y + 62.0),
    letters: (VALUE.coloured(CYAN), entry::ROOM),
};
/// Where the lists of waypoints stand, over the map. Assumed.
pub(super) const LISTS: Point = pt(BOX_X + WIDE - submenu::SIZE[0], WINDOW.y + 155.0);
/// The way to the waypoint: the left end of its names and of its figures, and the middle of its two lines.
const WAY_X: [f32; 2] = [WINDOW.x + 21.5, WINDOW.x + 64.0];
const WAY_Y: [f32; 2] = [WINDOW.y + 497.0, WINDOW.y + 522.0];
/// The left end of its region, latitude and longitude, and the middle of these lines.
const AT_X: f32 = WINDOW.x + 140.0;
const REGION_Y: f32 = WINDOW.y + 487.0;
const REGION_WIDE: f32 = 124.0;
const AT_Y: [f32; 2] = [WINDOW.y + 511.5, WINDOW.y + 530.5];
/// The letters: the names of the lines, what they say with its unit, and what stands alone.
const NAME: Text = Text::new(FaceId::Regular, 8.5, LABEL).left();
const VALUE: Text = Text::new(FaceId::Regular, 12.0, WHITE);
const UNIT: Text = VALUE.sized(8.5);
const NAMED: Text = VALUE.sized(9.5);
/// The window lies on the page like its menu, and the boxes look like the list of that.
pub(super) const BOX: Look = Look {
    name: NAMED.left(),
    around: GROUND,
    edge: 1.0,
};

/// The window with the waypoints of one name, its boxes and its foot of two lines.
pub(super) const ALIKE: Rect = Rect::new(570.0, 145.0, 439.0, 488.0);
const ALIKE_TITLE: Point = pt(ALIKE.x + 218.0, ALIKE.y + 21.0);
const ALIKE_NAME_X: f32 = ALIKE.x + 30.0;
const ALIKE_LEFT: f32 = ALIKE.x + 23.5;
const ALIKE_BOXES: [(&str, Rect); 3] = [
    ("Waypoint", alike_box(44.0, 41.0)),
    ("Duplicates", alike_box(108.5, 156.0)),
    ("Information", alike_box(288.0, 127.0)),
];
const ALIKE_IDENT: Point = pt(ALIKE_LEFT, ALIKE.y + 66.0);
const ALIKE_FOOT: [(f32, &str); 2] = [
    (440.5, "Press \"ENT\" to select duplicate or \"CLR\" to"),
    (469.5, "cancel"),
];
const ALIKE_LETTERS: Text = VALUE.sized(14.5);
const ALIKE_LINES: Lines = Lines {
    first: ALIKE.y + 138.0,
    pitch: 31.3,
    kind: ALIKE_LEFT,
    sign: ALIKE.x + 126.0,
    region: ALIKE.x + 176.0,
    lit: [167.0, 22.0],
    letters: ALIKE_LETTERS,
    told: [
        pt(ALIKE_LEFT, ALIKE.y + 310.5),
        pt(ALIKE_LEFT, ALIKE.y + 339.0),
        pt(ALIKE_LEFT + 2.5, ALIKE.y + 367.5),
        pt(ALIKE_LEFT + 2.5, ALIKE.y + 390.0),
    ],
    way: [
        pt(ALIKE.x + 289.5, ALIKE.y + 367.5),
        pt(ALIKE.x + 289.5, ALIKE.y + 397.0),
    ],
    unit: VALUE.sized(9.8),
};

/// A box in that window, so far below its upper edge and so high.
const fn alike_box(top: f32, high: f32) -> Rect {
    Rect::new(ALIKE.x + 10.5, ALIKE.y + top, 416.5, high)
}

/// Its field.
pub(super) fn field(window: &PlanWindow) -> Rect {
    match window {
        PlanWindow::Duplicates { .. } => ALIKE,
        PlanWindow::Entry { .. } => WINDOW,
        PlanWindow::Along { .. }
        | PlanWindow::Question { .. }
        | PlanWindow::Fault(_)
        | PlanWindow::Modified => ASKED,
    }
}

/// Draws the window over the page.
pub(super) fn draw(
    canvas: &mut Canvas<'_>,
    window: &PlanWindow,
    units: Units,
    layers: &Layers,
    ownship: Option<LatLon>,
) {
    canvas.layer(LayerId::Annunciation);
    let (search, is_dark, found, way, lists) = match window {
        PlanWindow::Entry {
            search,
            is_dark,
            found,
            way,
            lists,
        } => (search, *is_dark || lists.is_some(), found, *way, lists),
        PlanWindow::Duplicates { all, way } => {
            alike(canvas, all, *way, units);
            return;
        }
        PlanWindow::Along { .. }
        | PlanWindow::Question { .. }
        | PlanWindow::Fault(_)
        | PlanWindow::Modified => {
            plan_window::said(canvas, ASKED, window);
            return;
        }
    };
    ground(canvas, WINDOW);
    canvas.text(TITLE_AT, NAMED, TITLE);
    for (name, whole) in [
        ("Ident, Facility, City", IDENT),
        ("Map", MAP),
        ("Location", LOCATION),
    ] {
        named_box::draw_in(canvas, &BOX, name, NAME_X, whole);
    }
    let waypoint = found.as_ref().map(|found| &found.waypoint);
    map::mini::draw_waypoint(canvas, MAP, waypoint, ownship, layers);
    plan_window::waypoint(canvas, &PLACES, search, is_dark, waypoint);
    let [names, figures] = WAY_X;
    for (y, name) in WAY_Y.into_iter().zip(["BRG", "DIS"]) {
        canvas.text(pt(names, y + 1.0), NAME, name);
    }
    let ends = WAY_Y.map(|y| pt(figures, y));
    plan_window::way_to(canvas, ends, [VALUE, UNIT], (way, units.north));
    let ends = AT_Y.map(|y| pt(AT_X, y));
    let at = waypoint.map(|waypoint| waypoint.at);
    place::draw(canvas, ends, VALUE, (at, units.position));
    // Assumed: while the letters are the name of no waypoint there is none to accept.
    if let Some(found) = found {
        let region = pt(AT_X, REGION_Y);
        canvas.text_within(region, VALUE.left(), REGION_WIDE, &found.waypoint.region);
        let foot = if found.has_others {
            "Press \"ENT\" for duplicates"
        } else {
            "Press \"ENT\" to accept"
        };
        canvas.text(FOOT, VALUE, foot);
    }
    if let Some(lists) = lists {
        submenu::draw(canvas, LISTS, lists);
    }
}

/// Draws the window with the waypoints of one name.
pub(super) fn alike(canvas: &mut Canvas<'_>, all: &Duplicates, way: Placed<Ahead>, units: Units) {
    ground(canvas, ALIKE);
    canvas.text(ALIKE_TITLE, VALUE, DUPLICATES);
    for (name, whole) in ALIKE_BOXES {
        named_box::draw_in(canvas, &BOX, name, ALIKE_NAME_X, whole);
    }
    canvas.text(ALIKE_IDENT, ALIKE_LETTERS.left(), &all.ident);
    plan_window::duplicates(canvas, &ALIKE_LINES, all, way, units);
    for (y, words) in ALIKE_FOOT {
        canvas.text(pt(ALIKE_TITLE.x, ALIKE.y + y), VALUE, words);
    }
}

/// Draws an empty window.
pub(super) fn ground(canvas: &mut Canvas<'_>, window: Rect) {
    let edge = Rect::new(
        window.x + EDGE_WIDTH / 2.0,
        window.y + EDGE_WIDTH / 2.0,
        window.w - EDGE_WIDTH,
        window.h - EDGE_WIDTH,
    );
    canvas.rounded(edge, 5.0, Some(GROUND), Some((EDGE_WIDTH, EDGE)));
}

#[cfg(test)]
mod tests;
