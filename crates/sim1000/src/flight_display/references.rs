// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window with the speeds that the crew refers to.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-2-7, to about half a unit. That a speed on which
//! the cursor stands looks as the switch there does is assumed.
//! Above them stands the timer.

use sim_glass::{Canvas, FaceId, Rect, Rgba8, Text, pt};
use sim1000_avionics::flight_display::FlightDisplay;
use sim1000_avionics::speed_references::{Field, OF_THE_172S, Reference, ReferencesWindow, Speed};

use super::corner::{self, FIELD, WORDS};
use super::{flight_id, timer};

mod menu;
mod minimum;
use crate::colours::{BLACK, CYAN, GREEN};

/// The middle of the first speed, and from one to the next.
const FIRST: f32 = FIELD.y + 66.0;
const PITCH: f32 = 21.0;
/// Where the names begin, where the unit ends, and the middle of the star and of the switch.
const NAME: f32 = FIELD.x + 8.0;
const UNIT_END: f32 = FIELD.x + 197.0;
const STAR: f32 = FIELD.x + 204.0;
const SWITCH: f32 = FIELD.x + 263.0;
/// The arrows beside the switch: from its middle to where they begin, their length and half their height.
const ARROW: [f32; 3] = [24.0, 6.0, 4.5];
/// The ground under what the cursor stands on: its height, and how far it goes beyond the letters.
const CURSOR: [f32; 2] = [19.0, 1.0];
/// An arrow to where the switch cannot be turned.
const DARK: Rgba8 = Rgba8::rgb(90, 92, 90);

const FIGURES: Text = Text::new(FaceId::Regular, 14.0, CYAN).right();
const UNIT: Text = Text::new(FaceId::Regular, 9.0, CYAN).right();

/// Draws the window.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &FlightDisplay, window: &ReferencesWindow) {
    if let Some(menu) = &window.menu {
        menu::draw(canvas, menu);
        return;
    }
    corner::draw(canvas, "References");
    timer::in_window(canvas, &shown.clocks.timer, window);
    let cursor = window.field;
    let mut y = FIRST;
    for (line, (speed, set)) in OF_THE_172S.iter().zip(&shown.settings.speeds).enumerate() {
        canvas.text(pt(NAME, y), WORDS.left(), speed.name);
        knots(canvas, y, speed, set, cursor == Field::Knots(line));
        switch(canvas, y, set.is_on, cursor == Field::Switch(line));
        y += PITCH;
    }
    minimum::draw(canvas, shown.settings.minimum, cursor);
    let is_here = cursor == Field::FlightId;
    flight_id::in_window(canvas, &shown.settings.flight_id, is_here);
}

/// The ground of the cursor under letters from `left` to `right`.
pub(super) fn under(canvas: &mut Canvas<'_>, y: f32, [left, right]: [f32; 2]) {
    let [high, beyond] = CURSOR;
    let ground = Rect::new(
        left - beyond,
        y - high / 2.0,
        right - left + 2.0 * beyond,
        high,
    );
    canvas.fill(ground, CYAN);
}

/// The colour of these letters, with the ground of the cursor under them if it `is_here`.
fn coloured(canvas: &mut Canvas<'_>, y: f32, ends: [f32; 2], is_here: bool) -> Rgba8 {
    if !is_here {
        return CYAN;
    }
    under(canvas, y, ends);
    BLACK
}

/// How high the speed is, with a star when that is not what it is at first.
fn knots(canvas: &mut Canvas<'_>, y: f32, speed: &Speed, set: &Reference, is_here: bool) {
    let figures = set.knots.to_string();
    let end = UNIT_END - canvas.width(UNIT, "KT") - 1.0;
    let left = end - canvas.width(FIGURES, &figures);
    let colour = coloured(canvas, y, [left, UNIT_END], is_here);
    canvas.text(pt(end, y), FIGURES.coloured(colour), &figures);
    // It stands on the line of the figures.
    let low = y + (FIGURES.size - UNIT.size) / 2.0;
    canvas.text(pt(UNIT_END, low), UNIT.coloured(colour), "KT");
    if set.knots != speed.first {
        canvas.text(pt(STAR, y), WORDS, "*");
    }
}

/// Whether the speed has its flag, between two arrows. That to the side to which the switch can be turned is
/// green.
fn switch(canvas: &mut Canvas<'_>, y: f32, is_on: bool, is_here: bool) {
    let word = if is_on { "On" } else { "Off" };
    let style = Text::new(FaceId::Regular, 13.0, CYAN);
    let half = canvas.width(style, word) / 2.0;
    let colour = coloured(canvas, y, [SWITCH - half, SWITCH + half], is_here);
    canvas.text(pt(SWITCH, y), style.coloured(colour), word);
    let [from, ..] = ARROW;
    arrows(canvas, y, [SWITCH - from, SWITCH + from], [is_on, !is_on]);
}

/// The two arrows with their feet here. That to the side to which the choice can be turned is green.
fn arrows(
    canvas: &mut Canvas<'_>,
    y: f32,
    [left, right]: [f32; 2],
    [to_left, to_right]: [bool; 2],
) {
    let [_, long, half] = ARROW;
    for (side, foot, is_way) in [(-1.0, left, to_left), (1.0, right, to_right)] {
        let points = [
            pt(foot, y - half),
            pt(foot + side * long, y),
            pt(foot, y + half),
        ];
        canvas.polygon(&points, if is_way { GREEN } else { DARK });
    }
}

#[cfg(test)]
mod tests;
