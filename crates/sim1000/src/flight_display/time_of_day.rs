// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The time of day in the lower right corner, below the timer.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-2-1, to about a unit.

use sim_glass::{Canvas, FaceId, LayerId, Rect, Text, pt};
use sim1000_avionics::flight_display::FlightDisplay;

use super::missing;
use crate::clock;
use crate::colours::WHITE;

pub(super) const FIELD: Rect = Rect::new(900.0, 715.0, 124.0, 21.0);
/// Where the name begins and the time ends, and the middle of their letters.
const NAME_AT: [f32; 2] = [902.5, 727.0];
const TIME_AT: [f32; 2] = [1_018.7, 726.2];
const NAME: Text = Text::new(FaceId::Regular, 11.0, WHITE).left();
/// The room of two lines.
const PAIR: f32 = 21.0;
const TIME: Text = Text::new(FaceId::Regular, 14.0, WHITE).right();
/// The letters of a half of the day, and how large the figures are beside them, so that both have room. Assumed.
const HALF: Text = TIME.sized(9.5);
const BESIDE_HALF: f32 = 12.0;

/// Draws the time. A line stands for each figure while it is not known. At an unusual attitude it goes.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &FlightDisplay) {
    if shown.is_unusual {
        return;
    }
    canvas.layer(LayerId::Annunciation);
    let [x, y] = NAME_AT;
    let format = shown.clocks.format;
    canvas.text(pt(x, y), NAME, clock::name(format));
    let [x, y] = TIME_AT;
    if let Some(time) = shown.clocks.time_of_day {
        let (figures, half) = clock::written(time, format);
        if half.is_empty() {
            canvas.text(pt(x, y), TIME, &figures);
            return;
        }
        let ends = x - canvas.width(HALF, half) - 1.0;
        canvas.text(pt(ends, y), TIME.sized(BESIDE_HALF), &figures);
        canvas.text(pt(x, y), HALF, half);
        return;
    }
    let mut end = x;
    for part in 0..3 {
        if part > 0 {
            canvas.text(pt(end, y), TIME, ":");
            end -= canvas.width(TIME, ":");
        }
        missing::draw(canvas, pt(end - 1.0, y), 2, WHITE);
        end -= PAIR;
    }
}

#[cfg(test)]
mod tests;
