// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window that selects what the distance measuring equipment follows, in the lower right corner.
//!
//! Places and sizes are derived from 02177-03b#fig-4-15 and #fig-4-20, fitted to the lower right corner window.
//! The receiver for beacons is not installed, so only the pairing row and its list are drawn.

use sim_glass::{Canvas, FaceId, Rect, Rgba8, Text, pt};
use sim1000_avionics::bearings::dme::{DmeWindow, TITLE};
use sim1000_avionics::setup::Follows;

use super::corner::{self, FIELD};
use crate::box_edge;
use crate::colours::{BLACK, CYAN, WHITE};

/// Where the row with the pairing sits.
const ROW_Y: f32 = FIELD.y + 52.0;
const LABEL_X: f32 = FIELD.x + 12.0;
const MODE_LABEL_X: f32 = FIELD.x + 74.0;
const VALUE_X: f32 = FIELD.x + 124.0;
/// The ground behind the highlighted pairing mode.
const HIGHLIGHT_H: f32 = 22.0;
const HIGHLIGHT_PAD: f32 = 3.0;
/// The drop-down list of pairings when the small knob opens it.
const LIST: Rect = Rect::new(FIELD.x + 121.0, FIELD.y + 72.0, 68.0, 80.0);
const LIST_GROUND: Rgba8 = Rgba8::rgb(42, 44, 42);
const LIST_FIRST_Y: f32 = LIST.y + 16.0;
const LIST_PITCH: f32 = 24.0;
const DIVIDER: Rgba8 = Rgba8::rgb(96, 98, 96);

const LABEL: Text = Text::new(FaceId::Regular, 13.0, WHITE).left();
const VALUE: Text = Text::new(FaceId::Regular, 15.0, WHITE);

/// Draws the tuning window.
pub(super) fn draw(canvas: &mut Canvas<'_>, window: &DmeWindow) {
    corner::draw(canvas, TITLE);
    canvas.fill(
        Rect::new(FIELD.x + 6.0, ROW_Y + 18.0, FIELD.w - 12.0, 1.0),
        DIVIDER,
    );
    canvas.text(pt(LABEL_X, ROW_Y), LABEL, "DME");
    canvas.text(pt(MODE_LABEL_X, ROW_Y), LABEL, "Mode");
    let current = window.list.unwrap_or(window.mode).label();
    let wide = canvas.width(VALUE, current);
    let ground = Rect::new(
        VALUE_X - HIGHLIGHT_PAD,
        ROW_Y - HIGHLIGHT_H / 2.0,
        wide + 2.0 * HIGHLIGHT_PAD,
        HIGHLIGHT_H,
    );
    canvas.fill(ground, CYAN);
    canvas.text(pt(VALUE_X, ROW_Y), VALUE.coloured(BLACK).left(), current);
    if let Some(selected) = window.list {
        list(canvas, selected);
    }
}

/// Draws the drop-down list with `selected` in cyan and the others in white.
fn list(canvas: &mut Canvas<'_>, selected: Follows) {
    canvas.rounded(LIST, 6.0, Some(LIST_GROUND), None);
    box_edge::draw(canvas, LIST, 6.0, 1.0);
    for (index, item) in Follows::ALL.into_iter().enumerate() {
        let y = LIST_FIRST_Y + LIST_PITCH * index as f32;
        let colour = if item == selected { CYAN } else { WHITE };
        canvas.text(
            pt(LIST.x + 8.0, y),
            VALUE.coloured(colour).left(),
            item.label(),
        );
    }
}

#[cfg(test)]
mod tests;
