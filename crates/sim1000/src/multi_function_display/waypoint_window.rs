// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window in which a waypoint of the flight plan is entered.
//!
//! No figure shows it. Its place and its first box are derived from 02177-03b#fig-5-38, which has the window of
//! the direct-to, to about two units; the second box is assumed.
//!
//! Not here yet: the map around the waypoint, and the way to it.

use sim_glass::{Canvas, FaceId, LayerId, Rect, Text, pt};
use sim1000_avionics::plan_work::PlanWindow;

use super::named_box::{self, EDGE, GROUND};
use crate::colours::WHITE;
use crate::plan_window::{self, Places, TITLE};
use crate::question;

/// The window with the waypoint, and what is asked or said over the page.
const WINDOW: Rect = Rect::new(735.4, 68.0, 285.0, 262.0);
const ASKED: Rect = Rect::new(640.0, 330.0, 334.0, question::HIGH);
const TITLE_Y: f32 = 83.0;
const NAME_X: f32 = 774.0;
const IDENT: Rect = Rect::new(753.9, 107.4, 249.9, 100.6);
const PLACE: Rect = Rect::new(753.9, 232.0, 249.9, 78.0);
const PLACES: Places = Places {
    left: 760.0,
    width: 238.0,
    lines: [131.2, 161.0, 257.0, 286.0],
};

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
    canvas.text(pt(WINDOW.centre().x, TITLE_Y), title, TITLE);
    named_box::draw(canvas, "Ident, Facility, City", NAME_X, IDENT);
    named_box::draw(canvas, "Information", NAME_X, PLACE);
    plan_window::waypoint(canvas, &PLACES, *entry, *is_dark, point.as_ref());
}
