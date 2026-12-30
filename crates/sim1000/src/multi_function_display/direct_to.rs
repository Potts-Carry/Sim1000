// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window of the direct course over the right of the page.
//!
//! Its places and sizes are derived: measured in 02177-03b#fig-5-38, made larger until the window has the width
//! of the one in which a waypoint is entered.

use avionics_base::earth::LatLon;
use sim_glass::{Canvas, FaceId, LayerId, Rect, Text, pt};
use sim1000_avionics::direct_to::{DirectWindow, Over};
use sim1000_avionics::map::Layers;
use sim1000_avionics::plan_work::PlanWindow;
use sim1000_avionics::setup::Units;

use super::menu;
use super::named_box::{self, Look};
use super::waypoint_window::{self, ASKED, BOX, WINDOW};
use crate::colours::{CYAN, WHITE};
use crate::direct_to::{self, Places, TITLE};
use crate::entry::LARGE_ROOM;
use crate::{map, plan_window, submenu};

const LEFT: f32 = WINDOW.x + 23.5;
const SMALL: Text = Text::new(FaceId::Regular, 12.0, WHITE);
const VALUE: Text = Text::new(FaceId::Regular, 15.0, CYAN);
const NAME: f32 = WINDOW.x + 38.0;
const BOXES: [(&str, Rect); 5] = [
    ("Ident, Facility, City", boxed(46.5, 256.0, 102.0)),
    ("VNV", boxed(174.5, 256.0, 42.0)),
    ("Map", boxed(242.5, 256.0, 216.0)),
    ("Location", boxed(483.5, 256.0, 43.0)),
    ("Course", boxed(551.5, 127.5, 43.0)),
];
const ALTITUDE: f32 = WINDOW.y + 202.0;
const LOCATION: f32 = WINDOW.y + 506.0;
const PLACES: Places = Places {
    waypoint: plan_window::Places {
        left: LEFT,
        ident: WINDOW.y + 72.0,
        whole: 90.0,
        name: Some(([LEFT, WINDOW.y + 101.5], 246.0)),
        city: Some(([LEFT, WINDOW.y + 131.5], 246.0)),
        sign: pt(WINDOW.x + 123.5, WINDOW.y + 72.0),
        letters: (VALUE, LARGE_ROOM),
    },
    names: &[
        (pt(LEFT, LOCATION + 0.5), "BRG"),
        (pt(WINDOW.x + 132.0, LOCATION + 0.5), "DIS"),
    ],
    altitude: pt(LEFT, ALTITUDE),
    offset: pt(WINDOW.x + 249.5, ALTITUDE),
    way: [
        pt(WINDOW.x + 61.0, LOCATION),
        pt(WINDOW.x + 171.0, LOCATION),
    ],
    course: pt(WINDOW.x + 60.0, WINDOW.y + 574.0),
    buttons: [
        Rect::new(WINDOW.x + 18.0, WINDOW.y + 620.5, 97.0, 26.0),
        Rect::new(WINDOW.x + 208.5, WINDOW.y + 620.5, 63.0, 26.0),
    ],
    value: VALUE,
    small: SMALL,
    button: Text::new(FaceId::Regular, 15.0, WHITE),
};
/// The left end of the region of the waypoint, and its room.
const REGION: [f32; 2] = [WINDOW.x + 145.0, 122.0];

/// A box so far below the upper edge of the window, so wide and so high.
const fn boxed(top: f32, wide: f32, high: f32) -> Rect {
    Rect::new(WINDOW.x + 16.0, WINDOW.y + top, wide, high)
}

/// Its field.
pub(super) fn field(window: &DirectWindow) -> Rect {
    match (&window.menu, &window.over) {
        (Some(open), _) => menu::field(open),
        (None, Some(Over::Duplicates(_))) => waypoint_window::ALIKE,
        // What is said reaches beyond the window to the left.
        (None, Some(Over::Fault(_))) => {
            Rect::new(ASKED.x, WINDOW.y, WINDOW.x + WINDOW.w - ASKED.x, WINDOW.h)
        }
        (None, None) => WINDOW,
    }
}

/// Draws the window over the page, or what stands over it.
pub(super) fn draw(
    canvas: &mut Canvas<'_>,
    window: &DirectWindow,
    units: Units,
    layers: &Layers,
    ownship: Option<LatLon>,
) {
    if let Some(open) = &window.menu {
        menu::draw(canvas, open);
        return;
    }
    canvas.layer(LayerId::Annunciation);
    if let Some(Over::Duplicates(all)) = &window.over {
        waypoint_window::alike(canvas, all, window.way, units);
        return;
    }
    waypoint_window::ground(canvas, WINDOW);
    canvas.text(pt(WINDOW.x + 145.5, WINDOW.y + 22.0), SMALL, TITLE);
    let look = Look {
        name: SMALL.left(),
        ..BOX
    };
    for (name, whole) in BOXES {
        named_box::draw_in(canvas, &look, name, NAME, whole);
    }
    let map_box = BOXES[2].1;
    let waypoint = window.found.as_ref().map(|found| &found.waypoint);
    map::mini::draw_waypoint(canvas, map_box, waypoint, ownship, layers);
    direct_to::draw(canvas, &PLACES, window, units.north);
    if let Some(found) = &window.found {
        let [left, wide] = REGION;
        let region = pt(left, PLACES.waypoint.ident);
        let white = VALUE.coloured(WHITE).left();
        canvas.text_within(region, white, wide, &found.waypoint.region);
    }
    if let Some(lists) = &window.lists {
        submenu::draw(canvas, waypoint_window::LISTS, lists);
    }
    if let Some(Over::Fault(why)) = window.over {
        plan_window::said(canvas, ASKED, &PlanWindow::Fault(why));
    }
}

#[cfg(test)]
mod tests;
