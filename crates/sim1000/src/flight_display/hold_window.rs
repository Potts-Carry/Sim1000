// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The `Hold at` popup in the lower right corner of the flight display (`FPL-150..158`).

use sim_glass::{Canvas, FaceId, Rect, Text, pt};
use sim1000_avionics::hold_window::HoldWindow;
use sim1000_avionics::plan_work::PlanWindow;
use sim1000_avionics::setup::Units;

use super::corner::{self, EDGE_WIDTH, FIELD};
use super::plan_window;
use crate::colours::{CYAN, LABEL, WHITE};
use crate::hold_window::{self, Places, TITLE};

const LABEL_TEXT: Text = Text::new(FaceId::Regular, 11.5, LABEL);
const VALUE_TEXT: Text = Text::new(FaceId::Regular, 13.0, CYAN);
const UNIT_TEXT: Text = Text::new(FaceId::Regular, 10.5, CYAN);
const BUTTON_TEXT: Text = Text::new(FaceId::Regular, 14.0, WHITE);
const HINT_TEXT: Text = Text::new(FaceId::Regular, 10.0, LABEL);

const HEADER_RULE_Y: f32 = FIELD.y + 44.0;
const FOOT_RULE_Y: f32 = FIELD.y + 183.0;

const PLACES: Places = Places {
    header_left: pt(FIELD.x + 8.5, FIELD.y + 34.0),
    header_right: pt(FIELD.x + FIELD.w - 8.5, FIELD.y + 34.0),
    label_x: FIELD.x + 8.5,
    value_x: FIELD.x + 76.0,
    rows_y: [
        FIELD.y + 58.0,
        FIELD.y + 78.0,
        FIELD.y + 98.0,
        FIELD.y + 118.0,
        FIELD.y + 138.0,
        FIELD.y + 158.0,
    ],
    map: Rect::new(FIELD.x + 168.0, FIELD.y + 48.0, 130.0, 131.0),
    has_map_label: false,
    button: Rect::new(FIELD.x + 196.0, FIELD.y + 189.0, 102.0, 24.0),
    label: LABEL_TEXT,
    value: VALUE_TEXT,
    unit: UNIT_TEXT,
    button_text: BUTTON_TEXT,
};

/// Draws the PFD `Hold at` popup inside [`corner::FIELD`].
pub(super) fn draw(canvas: &mut Canvas<'_>, window: &HoldWindow, units: Units) {
    corner::draw(canvas, TITLE);
    for y in [HEADER_RULE_Y, FOOT_RULE_Y] {
        let rule = Rect::new(FIELD.x + EDGE_WIDTH, y, FIELD.w - 2.0 * EDGE_WIDTH, 1.0);
        canvas.fill(rule, WHITE);
    }
    hold_window::draw(canvas, &PLACES, window, units.north);
    canvas.text(
        pt(FIELD.x + 8.5, FIELD.y + 201.0),
        HINT_TEXT.left(),
        "ENT Next  CLR Cancel",
    );
    if let Some(why) = window.fault {
        crate::plan_window::said(canvas, plan_window::ASKED, &PlanWindow::Fault(why));
    }
}
