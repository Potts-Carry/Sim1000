// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window in which a waypoint of the flight plan is entered.
//!
//! Its places and sizes are derived: measured in the figure of 02177-03b#s5-3, which has the original size, to
//! about a unit. The figure is cut off below its last line; that the window goes on to the foot of the page is
//! derived from 02177-03b#fig-5-38, which has that of the direct-to.
//!
//! Not here yet: the map around the waypoint, whose box is empty, and the region in which it lies.

use sim_glass::{Align, Canvas, FaceId, LayerId, Point, Rect, Text, pt};
use sim1000_avionics::navigation_status::Ahead;
use sim1000_avionics::plan_work::PlanWindow;

use super::named_box::{self, EDGE, GROUND};
use crate::colours::{LABEL, WHITE};
use crate::plan_list::distance;
use crate::plan_window::{self, Places, TITLE};
use crate::{place, question};

/// The window with the waypoint, and what is asked or said over the page.
const WINDOW: Rect = Rect::new(731.0, 58.0, 293.0, 680.0);
const ASKED: Rect = Rect::new(640.0, 330.0, 334.0, question::HIGH);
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
    width: 246.0,
    lines: [WINDOW.y + 56.0, WINDOW.y + 80.5],
    sign: pt(WINDOW.x + 230.0, WINDOW.y + 62.0),
};
/// The way to the waypoint: the left end of its names and of its figures, and the middle of its two lines.
const WAY_X: [f32; 2] = [WINDOW.x + 21.5, WINDOW.x + 64.0];
const WAY_Y: [f32; 2] = [WINDOW.y + 497.0, WINDOW.y + 522.0];
/// The left end of its latitude and longitude, and the middle of these lines.
const AT_X: f32 = WINDOW.x + 140.0;
const AT_Y: [f32; 2] = [WINDOW.y + 511.5, WINDOW.y + 530.5];
const NAME: Text = Text::new(FaceId::Regular, 11.5, LABEL).left();
const VALUE: Text = Text::new(FaceId::Regular, 15.0, WHITE).left();
const ACCEPT: Text = Text::new(FaceId::Regular, 15.0, WHITE);

/// Its field.
pub(super) fn field(window: &PlanWindow) -> Rect {
    match window {
        PlanWindow::Entry { .. } => WINDOW,
        PlanWindow::Question { .. } | PlanWindow::Fault(_) | PlanWindow::Modified => ASKED,
    }
}

/// Draws the window over the page.
pub(super) fn draw(canvas: &mut Canvas<'_>, window: &PlanWindow) {
    canvas.layer(LayerId::Annunciation);
    let PlanWindow::Entry {
        entry,
        is_dark,
        point,
        way,
    } = window
    else {
        plan_window::said(canvas, ASKED, window);
        return;
    };
    let edge = Rect::new(
        WINDOW.x + 1.0,
        WINDOW.y + 1.0,
        WINDOW.w - 2.0,
        WINDOW.h - 2.0,
    );
    canvas.rounded(edge, 5.0, Some(GROUND), Some((2.0, EDGE)));
    let title = Text::new(FaceId::Regular, 13.5, WHITE);
    canvas.text(TITLE_AT, title, TITLE);
    named_box::draw(canvas, "Ident, Facility, City", NAME_X, IDENT);
    named_box::draw(canvas, "Map", NAME_X, MAP);
    named_box::draw(canvas, "Location", NAME_X, LOCATION);
    plan_window::waypoint(canvas, &PLACES, *entry, *is_dark, point.as_ref());
    location(
        canvas,
        point.as_ref().map(|point| place::written(point.at)),
        way,
    );
    // Assumed: while the letters are the name of no waypoint there is none to accept.
    if point.is_some() {
        canvas.text(FOOT, ACCEPT, "Press \"ENT\" to accept");
    }
}

/// The way to the waypoint and its place, with lines for what is not known, as in the bar of the flight display.
fn location(canvas: &mut Canvas<'_>, at: Option<[String; 2]>, way: &Ahead) {
    let [names, figures] = WAY_X;
    let [bearing, far] = WAY_Y;
    canvas.text(pt(names, bearing + 1.0), NAME, "BRG");
    let degrees = way
        .bearing
        .and_then(|bearing| glass_instruments::whole_degrees(bearing.0 as f32));
    let degrees = degrees.map_or_else(
        || "___\u{b0}".to_owned(),
        |degrees| format!("{degrees:03}\u{b0}"),
    );
    canvas.text(pt(figures, bearing), VALUE, &degrees);
    canvas.text(pt(names, far + 1.0), NAME, "DIS");
    let nm = way.distance_nm.map(distance);
    let runs = [
        (VALUE, nm.as_deref().unwrap_or("__._")),
        (VALUE.sized(10.5), "NM"),
    ];
    canvas.runs(pt(figures, far), Align::Left, &runs);
    let at = at.unwrap_or_else(|| place::UNKNOWN.map(str::to_owned));
    for (y, line) in AT_Y.into_iter().zip(&at) {
        canvas.text(pt(AT_X, y), VALUE, line);
    }
}

#[cfg(test)]
mod tests;
