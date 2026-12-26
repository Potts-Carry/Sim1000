// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The time of day in the lower right corner, below the timer.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-2-1, to about a unit.
//!
//! Not here yet: the two formats of the local time, which the setup page chooses.

use sim_glass::{Canvas, FaceId, LayerId, Rect, Text, pt};
use sim1000_avionics::flight_display::FlightDisplay;
use sim1000_avionics::utility::figures;

use crate::colours::WHITE;

pub(super) const FIELD: Rect = Rect::new(900.0, 715.0, 124.0, 21.0);
/// Where the name begins and the time ends, and the middle of their letters.
const NAME_AT: [f32; 2] = [902.5, 727.0];
const TIME_AT: [f32; 2] = [1_018.7, 726.2];
const NAME: Text = Text::new(FaceId::Regular, 11.0, WHITE).left();
const TIME: Text = Text::new(FaceId::Regular, 14.0, WHITE).right();

/// Draws the time. A line stands for each figure while it is not known. At an unusual attitude it goes.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &FlightDisplay) {
    if shown.is_unusual {
        return;
    }
    canvas.layer(LayerId::Annunciation);
    let [x, y] = NAME_AT;
    canvas.text(pt(x, y), NAME, "UTC");
    let written = shown
        .clocks
        .time_of_day
        .map_or("__:__:__".to_owned(), |time| {
            let [a, b, c, d, e, f] = figures(time);
            format!("{a}{b}:{c}{d}:{e}{f}")
        });
    let [x, y] = TIME_AT;
    canvas.text(pt(x, y), TIME, &written);
}

#[cfg(test)]
mod tests;
