// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window of the crew alerts, right of the vertical speed.
//!
//! Places, sizes and colours are derived: measured in 02177-03b#fig-a-1, and the inverse line in #fig-a-2.
//! How a line looks that flashes in its dark half is assumed: its words are not there. So is that the window
//! lies over those of the lower right corner, which it reaches from the third line on: ANN-350.

use sim_glass::{Canvas, FaceId, LayerId, Rect, Rgba8, Text, pt};
use sim1000_avionics::crew_alerts::Level;
use sim1000_avionics::crew_window::{CrewLine, LINES};
use sim1000_avionics::flight_display::FlightDisplay;

use crate::colours::{BLACK, GAUGE_AMBER, GAUGE_RED, GREEN, WHITE};
use crate::scroll_bar::{self, Bar};

/// A window with every line, and the line at its foot.
pub(super) const FIELD: Rect = Rect::new(877.0, 424.0, 146.0, PITCH * (LINES as f32 + 1.0));
/// From one line to the next.
const PITCH: f32 = 20.0;
/// Where the words begin.
const LEFT: f32 = FIELD.x + 2.0;
/// The line between two alerts begins and ends so far inside the window.
const INSET: f32 = 5.0;
/// The bar beside a list that is too long, which has no figure: assumed.
const BAR_X: f32 = FIELD.x + FIELD.w - 6.0;
/// The words at the foot, how many are away above and below, and the arrow behind each number.
const FOOT: f32 = FIELD.x + 15.5;
const AWAY: [f32; 2] = [FIELD.x + 86.0, FIELD.x + 122.0];
/// The arrow: how far behind the number its middle is, how high it is, and its tip.
const ARROW: [f32; 3] = [6.0, 13.0, 3.5];
const WORDS: Text = Text::new(FaceId::Regular, 14.0, WHITE);

const GROUND: Rgba8 = Rgba8::rgb(38, 41, 42);
const EDGE: Rgba8 = Rgba8::rgb(90, 96, 98);
const FAINT: Rgba8 = Rgba8::rgb(125, 130, 132);

/// Draws the window over the display. Without an alert there is none.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &FlightDisplay) {
    let window = &shown.crew;
    let lines = window.lines.iter().flatten();
    let count = lines.clone().count();
    if count == 0 {
        return;
    }
    canvas.layer(LayerId::Annunciation);
    let foot = PITCH.mul_add(count as f32, FIELD.y);
    let whole = Rect::new(FIELD.x, FIELD.y, FIELD.w, foot + PITCH - FIELD.y);
    canvas.fill(whole, GROUND);
    let mut y = FIELD.y;
    let mut above: Option<&CrewLine> = None;
    for line in lines {
        alert(canvas, y, line);
        if above.is_some_and(|above| above.is_acknowledged != line.is_acknowledged) {
            between(canvas, y, WHITE);
        }
        above = Some(line);
        y += PITCH;
    }
    // A line that is filled ends the list by itself.
    if above.is_some_and(|last| ground(last).is_none()) {
        between(canvas, foot, EDGE);
    }
    let [up, down] = window.away;
    at_foot(canvas, foot + PITCH / 2.0, [up, down]);
    canvas.frame(whole, 1.0, EDGE);
    let bar = Bar {
        x: BAR_X,
        ends: [FIELD.y + 6.0, foot - 6.0],
        thumb: [3.0, 8.0],
    };
    scroll_bar::draw(canvas, &bar, [up, count, up + count + down]);
}

const fn colour(level: Level) -> Rgba8 {
    match level {
        Level::Warning => GAUGE_RED,
        Level::Caution => GAUGE_AMBER,
        Level::Advisory => WHITE,
        Level::Safe => GREEN,
    }
}

/// The ground of a line that stands inverse: a caution or an advisory that is new. The words of a warning
/// are red on the dark ground, whether it is new or not.
fn ground(line: &CrewLine) -> Option<Rgba8> {
    let is_inverse = matches!(line.level, Level::Caution | Level::Advisory);
    (is_inverse && !line.is_acknowledged).then(|| colour(line.level))
}

fn alert(canvas: &mut Canvas<'_>, top: f32, line: &CrewLine) {
    if line.is_dark {
        return;
    }
    let ground = ground(line);
    if let Some(ground) = ground {
        canvas.fill(Rect::new(FIELD.x, top, FIELD.w, PITCH), ground);
    }
    let colour = ground.map_or_else(|| colour(line.level), |_| BLACK);
    let words = WORDS.left().coloured(colour);
    let room = BAR_X - LEFT - 3.0;
    canvas.text_within(pt(LEFT, top + PITCH / 2.0), words, room, line.words);
}

fn between(canvas: &mut Canvas<'_>, y: f32, colour: Rgba8) {
    let line = Rect::new(FIELD.x + INSET, y - 0.5, FIELD.w - 2.0 * INSET, 1.0);
    canvas.fill(line, colour);
}

/// The grey line at the foot: how many alerts are scrolled away on either side.
fn at_foot(canvas: &mut Canvas<'_>, y: f32, away: [usize; 2]) {
    let words = WORDS.coloured(FAINT);
    canvas.text(pt(FOOT, y), words.left(), "CAS");
    let [beside, high, tip] = ARROW;
    for ((count, x), up) in away.into_iter().zip(AWAY).zip([-1.0, 1.0]) {
        canvas.text(pt(x, y), words.right(), &count.to_string());
        let x = x + beside;
        let end = y + up * high / 2.0;
        canvas.line(pt(x, y - up * high / 2.0), pt(x, end), 1.5, FAINT);
        for side in [-tip, tip] {
            canvas.line(pt(x + side, end - up * tip), pt(x, end), 1.5, FAINT);
        }
    }
}

#[cfg(test)]
mod tests;
