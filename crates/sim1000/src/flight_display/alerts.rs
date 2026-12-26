// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window with the messages of the system, at the lower right.
//!
//! Places and sizes are derived: where it stands from 02177-03b#fig-a-1, and what is in it measured in
//! #fig-1-19 and #fig-5-83. How far a message is from the line above it is assumed: as far as the first one
//! is from the line under the title.

use sim_glass::{Canvas, FaceId, LayerId, Rect, Rgba8, Text, pt};
use sim1000_avionics::alerts_window::AlertsWindow;

use crate::colours::{BLACK, CYAN, WHITE};

/// The whole window.
pub(super) const FIELD: Rect = Rect::new(717.0, 490.0, 306.0, 221.0);
const EDGE_WIDTH: f32 = 3.0;
/// The middle of the title, and the line below it.
const TITLE: f32 = FIELD.y + 13.0;
const RULE: f32 = FIELD.y + 23.0;
/// The middle of the first message, from one to the next, and where they begin.
const FIRST: f32 = FIELD.y + 37.5;
const PITCH: f32 = 34.5;
const LEFT: f32 = FIELD.x + 9.0;
/// The ground of the head that is selected.
const SELECTED: f32 = 20.0;
/// The line between two messages: how far above the lower one, its left edge and its length.
const LINE: [f32; 3] = [14.5, 728.0, 282.0];

const GROUND: Rgba8 = Rgba8::rgb(47, 48, 43);
const EDGE: Rgba8 = Rgba8::rgb(160, 168, 170);
const BETWEEN: Rgba8 = Rgba8::rgb(127, 128, 123);
const WORDS: Text = Text::new(FaceId::Regular, 12.0, WHITE);

/// Draws the window over the display.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &AlertsWindow) {
    canvas.layer(LayerId::Annunciation);
    let inset = EDGE_WIDTH / 2.0;
    let edge = Rect::new(
        FIELD.x + inset,
        FIELD.y + inset,
        FIELD.w - EDGE_WIDTH,
        FIELD.h - EDGE_WIDTH,
    );
    canvas.rounded(edge, 5.0, Some(GROUND), Some((EDGE_WIDTH, EDGE)));
    let title = pt(FIELD.centre().x, TITLE);
    canvas.text(title, WORDS.coloured(CYAN), "Alerts");
    let rule = Rect::new(FIELD.x + EDGE_WIDTH, RULE, FIELD.w - 2.0 * EDGE_WIDTH, 1.0);
    canvas.fill(rule, WHITE);
    let mut y = FIRST;
    for (line, came) in shown.messages.iter().flatten().enumerate() {
        if line > 0 {
            let [above, left, long] = LINE;
            canvas.fill(Rect::new(left, y - above, long, 1.0), BETWEEN);
        }
        let head = format!("SCHEDULER {}", came.number);
        let wide = canvas.width(WORDS, &head);
        let is_selected = line == shown.selected;
        if is_selected {
            let ground = Rect::new(LEFT - 1.0, y - SELECTED / 2.0, wide + 2.0, SELECTED);
            canvas.fill(ground, WHITE);
        }
        let colour = if is_selected { BLACK } else { WHITE };
        canvas.text(pt(LEFT, y), WORDS.left().coloured(colour), &head);
        let words = format!("  - {}", came.words);
        let at = LEFT + wide;
        let room = FIELD.x + FIELD.w - EDGE_WIDTH - at;
        canvas.text_within(pt(at, y), WORDS.left(), room, &words);
        y += PITCH;
    }
}

#[cfg(test)]
mod tests;
