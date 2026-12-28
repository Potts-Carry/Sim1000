// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window with the messages of the system, at the lower right.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-1-19, in #fig-5-83 and in the picture of
//! #s4-7-stuck-microphone.
//!
//! That a list that is longer than its window is scrolled only as far as the selected message needs is
//! assumed.

mod words;

use sim_glass::{Canvas, Rect, Rgba8, pt};
use sim1000_avionics::alerts_window::AlertsWindow;

use super::corner::{self, EDGE_WIDTH, FIELD, WORDS};
use crate::colours::{BLACK, WHITE};
use crate::scroll_bar::{self, Bar};

/// The middle of the first message, and where they begin.
const FIRST: f32 = FIELD.y + 37.5;
const LEFT: f32 = FIELD.x + 9.0;
/// From one row of a message to the next, and from its last row to the next message.
const ROW: f32 = 24.0;
const PITCH: f32 = 34.5;
/// The lowest middle of a row.
const LAST: f32 = FIELD.y + FIELD.h - EDGE_WIDTH - 12.0;
/// The ground of the head that is selected.
const SELECTED: f32 = 20.0;
/// The line between two messages: how far above the lower one, its left edge and its length. A row is no
/// longer than it.
const LINE: [f32; 3] = [14.5, 728.0, 282.0];
const RIGHT: f32 = LINE[1] + LINE[2];
const BAR: Bar = Bar {
    x: FIELD.x + 297.5,
    ends: [FIELD.y + 36.0, FIELD.y + 205.0],
    thumb: [5.0, 13.0],
};

const BETWEEN: Rgba8 = Rgba8::rgb(127, 128, 123);

/// A message as it stands in the window.
struct Message {
    head: String,
    /// How wide the head is. The first row goes on behind it.
    wide: f32,
    rows: Vec<String>,
}

impl Message {
    /// What it says is broken between two words where a row is full.
    fn new(canvas: &mut Canvas<'_>, [head, words]: [String; 2]) -> Self {
        let wide = canvas.width(WORDS, &head);
        let mut rows = Vec::new();
        let mut row = String::from("  -");
        let mut left = LEFT + wide;
        for word in words.split(' ') {
            let longer = format!("{row} {word}");
            if left + canvas.width(WORDS, &longer) > RIGHT {
                rows.push(row);
                row = word.to_owned();
                left = LEFT;
            } else {
                row = longer;
            }
        }
        rows.push(row);
        Self { head, wide, rows }
    }

    /// From its first row to its last.
    fn high(&self) -> f32 {
        ROW * self.rows.len().saturating_sub(1) as f32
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

/// How many of these messages fit in the window, from the first on.
fn fitting<'a>(messages: impl Iterator<Item = &'a Message>) -> usize {
    let mut y = FIRST;
    let fits = messages.take_while(|message| {
        let last = y + message.high();
        y = last + PITCH;
        last <= LAST
    });
    fits.count()
}

/// Draws the window over the display.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &AlertsWindow) {
    corner::draw(canvas, "Alerts");
    let came = shown.messages.iter().flatten();
    let all: Vec<_> = came
        .map(|came| Message::new(canvas, words::of(came)))
        .collect();
    let from = |above: usize| all.iter().skip(above);
    let is_seen = |above: &usize| above.saturating_add(fitting(from(*above))) > shown.selected;
    let above = (0..shown.selected).find(is_seen).unwrap_or(shown.selected);
    let lines = fitting(from(above));
    let mut y = FIRST;
    for (line, message) in from(above).take(lines).enumerate() {
        if line > 0 {
            let [above, left, long] = LINE;
            canvas.fill(Rect::new(left, y - above, long, 1.0), BETWEEN);
        }
        message.draw(canvas, y, above.saturating_add(line) == shown.selected);
        y += message.high() + PITCH;
    }
    scroll_bar::draw(canvas, &BAR, [above, lines, all.len()]);
}

#[cfg(test)]
mod tests;
