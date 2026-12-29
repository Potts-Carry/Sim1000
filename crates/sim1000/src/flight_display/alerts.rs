// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window with the messages of the system, at the lower right.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-a-1, in #fig-1-19, in #fig-5-83 and in the picture
//! of #s4-7-stuck-microphone.

mod words;

use sim_glass::{Canvas, Rect, Rgba8, pt};
use sim1000_avionics::alerts_window::{AlertsWindow, LINES};
use sim1000_avionics::messages::Came;
use sim1000_avionics::setup::North;

use super::corner::{self, FIELD, WORDS};
use crate::colours::{BLACK, WHITE};
use crate::scroll_bar::{self, Bar};

/// The middle of the first message, and where they begin.
const FIRST: f32 = FIELD.y + 37.5;
const LEFT: f32 = FIELD.x + 9.0;
/// From the first row of a message to its second.
const ROW: f32 = 24.0;
/// From one message to the next: each has the room of two rows, also one that needs one alone.
const PITCH: f32 = 63.0;
/// How much closer the letters of the first row may stand where the rest is too long for the second one. Basis:
/// assumed.
const CLOSER: f32 = 0.9;
/// The ground of the head that is selected.
const SELECTED: f32 = 20.0;
/// The line below a message: how far under the middle of its first row, its left edge and its length. A row is no
/// longer than it.
const LINE: [f32; 3] = [43.5, 728.0, 282.0];
const RIGHT: f32 = LINE[1] + LINE[2];
const BAR: Bar = Bar {
    x: FIELD.x + 297.5,
    ends: [FIELD.y + 36.0, FIELD.y + 205.0],
    thumb: [5.0, 13.0],
};

const BELOW: Rgba8 = Rgba8::rgb(127, 128, 123);

/// What a message says behind its head, broken `behind` one of these where this room in the first row is full. The
/// second row takes the rest.
fn broken(canvas: &mut Canvas<'_>, words: &str, room: f32, behind: &[char]) -> Vec<String> {
    let mut rows = Vec::new();
    let mut row = String::from("  - ");
    for part in words.split_inclusive(behind) {
        let longer = format!("{row}{part}");
        if rows.is_empty() && canvas.width(WORDS, longer.trim_end()) > room {
            rows.push(row.trim_end().to_owned());
            row = part.to_owned();
        } else {
            row = longer;
        }
    }
    rows.push(row);
    rows
}

/// A message as it stands in the window.
struct Message {
    head: String,
    /// How wide the head is. The first row goes on behind it.
    wide: f32,
    rows: Vec<String>,
}

impl Message {
    fn new(canvas: &mut Canvas<'_>, [head, words]: [String; 2]) -> Self {
        let wide = canvas.width(WORDS, &head);
        let room = RIGHT - LEFT;
        let mut rows = broken(canvas, &words, room - wide, &[' ']);
        // Closer letters make room for all messages but one, whose head and whose first word are long.
        for behind in [&[' '][..], &[' ', '-']] {
            if rows
                .last()
                .is_none_or(|row| canvas.width(WORDS, row) <= room)
            {
                break;
            }
            rows = broken(canvas, &words, (room - wide) / CLOSER, behind);
        }
        Self { head, wide, rows }
    }

    fn draw(&self, canvas: &mut Canvas<'_>, y: f32, is_selected: bool) {
        if is_selected {
            let ground = Rect::new(LEFT - 1.0, y - SELECTED / 2.0, self.wide + 2.0, SELECTED);
            canvas.fill(ground, WHITE);
        }
        let colour = if is_selected { BLACK } else { WHITE };
        canvas.text(pt(LEFT, y), WORDS.left().coloured(colour), &self.head);
        for (row, words) in self.rows.iter().enumerate() {
            let left = if row == 0 { LEFT + self.wide } else { LEFT };
            let at = pt(left, ROW.mul_add(row as f32, y));
            canvas.text_within(at, WORDS.left(), RIGHT - left, words);
        }
    }
}

/// Draws the window over the display, which counts directions from this `north`.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &AlertsWindow, north: North) {
    corner::draw(canvas, "Alerts");
    let all = shown.all();
    let count = all.clone().count();
    let mut y = FIRST;
    for (place, came) in all.enumerate().skip(shown.above).take(LINES) {
        let message = Message::new(canvas, words::of(&came, north));
        message.draw(canvas, y, place == shown.selected);
        // Below one of the scheduler there is none in #fig-1-19, where no other follows.
        let is_last = place.saturating_add(1) == count;
        if !(is_last && matches!(came, Came::Scheduled { .. })) {
            let [under, left, long] = LINE;
            canvas.fill(Rect::new(left, y + under, long, 1.0), BELOW);
        }
        y += PITCH;
    }
    scroll_bar::draw(canvas, &BAR, [shown.above, LINES, count]);
}

#[cfg(test)]
mod tests;
