// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The `Hold at` popup on the right side of the multi-function display (`FPL-150..158`).

use sim_glass::{Canvas, FaceId, LayerId, Rect, Text, pt};
use sim1000_avionics::hold_window::HoldWindow;
use sim1000_avionics::plan_work::PlanWindow;
use sim1000_avionics::setup::Units;

use super::named_box::{self, Look};
use super::waypoint_window::{self, ASKED, BOX, WINDOW};
use crate::colours::{CYAN, LABEL, WHITE};
use crate::hold_window::{self, Places, TITLE};
use crate::plan_window;

const LEFT: f32 = WINDOW.x + 24.0;
const NAME_X: f32 = WINDOW.x + 38.0;
const SMALL: Text = Text::new(FaceId::Regular, 12.0, WHITE);
const LABEL_TEXT: Text = Text::new(FaceId::Regular, 12.0, LABEL);
const VALUE_TEXT: Text = Text::new(FaceId::Regular, 15.0, CYAN);
const UNIT_TEXT: Text = Text::new(FaceId::Regular, 12.0, CYAN);
const BUTTON_TEXT: Text = Text::new(FaceId::Regular, 15.0, WHITE);

const HOLD_BOX: Rect = Rect::new(WINDOW.x + 16.0, WINDOW.y + 46.5, 256.0, 232.0);
const MAP_BOX: Rect = Rect::new(WINDOW.x + 16.0, WINDOW.y + 302.5, 256.0, 270.0);

const PLACES: Places = Places {
    header_left: pt(LEFT, WINDOW.y + 72.0),
    header_right: pt(WINDOW.x + 260.0, WINDOW.y + 72.0),
    label_x: LEFT,
    value_x: WINDOW.x + 132.0,
    rows_y: [
        WINDOW.y + 105.0,
        WINDOW.y + 134.0,
        WINDOW.y + 163.0,
        WINDOW.y + 192.0,
        WINDOW.y + 221.0,
        WINDOW.y + 250.0,
    ],
    map: MAP_BOX,
    has_map_label: true,
    button: Rect::new(WINDOW.x + 90.0, WINDOW.y + 620.5, 112.0, 26.0),
    label: LABEL_TEXT,
    value: VALUE_TEXT,
    unit: UNIT_TEXT,
    button_text: BUTTON_TEXT,
};

/// Screen region covered by the MFD `Hold at` popup.
pub(super) const fn field(window: &HoldWindow) -> Rect {
    if window.fault.is_some() {
        Rect::new(ASKED.x, WINDOW.y, WINDOW.x + WINDOW.w - ASKED.x, WINDOW.h)
    } else {
        WINDOW
    }
}

/// Draws the MFD `Hold at` popup over the right side of the page.
pub(super) fn draw(canvas: &mut Canvas<'_>, window: &HoldWindow, units: Units) {
    canvas.layer(LayerId::Annunciation);
    waypoint_window::ground(canvas, WINDOW);
    canvas.text(pt(WINDOW.x + 145.5, WINDOW.y + 22.0), SMALL, TITLE);
    let look = Look {
        name: SMALL.left(),
        ..BOX
    };
    named_box::draw_in(canvas, &look, "Holding Pattern", NAME_X, HOLD_BOX);
    named_box::draw_in(canvas, &look, "Map", NAME_X, MAP_BOX);
    hold_window::draw(canvas, &PLACES, window, units.north);
    if let Some(why) = window.fault {
        plan_window::said(canvas, ASKED, &PlanWindow::Fault(why));
    }
}
