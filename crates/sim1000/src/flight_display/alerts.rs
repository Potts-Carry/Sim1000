// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window with the messages of the system, at the lower right.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-1-19 and #fig-5-83. How far a message is from the line above it is assumed: as far as the first one
//! is from the line under the title.

use sim_glass::{Canvas, Rect, Rgba8, pt};
use sim1000_avionics::alerts_window::AlertsWindow;
use sim1000_avionics::messages::Came;

use super::corner::{self, EDGE_WIDTH, FIELD, WORDS};
use crate::colours::{BLACK, WHITE};

/// The middle of the first message, from one to the next, and where they begin.
const FIRST: f32 = FIELD.y + 37.5;
const PITCH: f32 = 34.5;
const LEFT: f32 = FIELD.x + 9.0;
/// The ground of the head that is selected.
const SELECTED: f32 = 20.0;
/// The line between two messages: how far above the lower one, its left edge and its length.
const LINE: [f32; 3] = [14.5, 728.0, 282.0];

const BETWEEN: Rgba8 = Rgba8::rgb(127, 128, 123);

/// What the message of the timer says, and its head.
const TIMER: [&str; 2] = ["TIMER EXPIRD", "Timer has expired."];

/// Draws the window over the display.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &AlertsWindow) {
    corner::draw(canvas, "Alerts");
    let mut y = FIRST;
    for (line, came) in shown.messages.iter().flatten().enumerate() {
        if line > 0 {
            let [above, left, long] = LINE;
            canvas.fill(Rect::new(left, y - above, long, 1.0), BETWEEN);
        }
        let (head, words) = match came {
            Came::Scheduled { number, words } => {
                (format!("SCHEDULER {number}"), format!("  - {words}"))
            }
            Came::TimerExpired => {
                let [head, words] = TIMER;
                (head.to_owned(), format!("  - {words}"))
            }
        };
        let wide = canvas.width(WORDS, &head);
        let is_selected = line == shown.selected;
        if is_selected {
            let ground = Rect::new(LEFT - 1.0, y - SELECTED / 2.0, wide + 2.0, SELECTED);
            canvas.fill(ground, WHITE);
        }
        let colour = if is_selected { BLACK } else { WHITE };
        canvas.text(pt(LEFT, y), WORDS.left().coloured(colour), &head);
        let at = LEFT + wide;
        let room = FIELD.x + FIELD.w - EDGE_WIDTH - at;
        canvas.text_within(pt(at, y), WORDS.left(), room, &words);
        y += PITCH;
    }
}

#[cfg(test)]
mod tests;
