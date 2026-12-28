// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The temperature of the air outside at the lower left, and right of it its difference from the standard.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-2-31, which has the original size, to about half
//! a unit. That of a value that is missing comes from the picture in 02177-03b#tab-1-1. The figure leaves the
//! field of the difference empty; that it is written like the temperature is assumed.
//!
//! Not here yet: degrees Fahrenheit, which the setup page chooses.

use avionics_base::readings::{Celsius, Reading};
use sim_glass::{Canvas, FaceId, LayerId, Rect, Rgba8, Text, pt};
use sim1000_avionics::flight_display::FlightDisplay;

use crate::colours::{LOST, WHITE};

/// The field of each, with the thin rule at its right.
const OUTSIDE: Rect = Rect::new(0.0, 687.5, 99.0, 47.5);
const STANDARD: Rect = Rect::new(100.0, 687.5, 99.0, 47.5);
/// Both of them.
pub(super) const FIELD: Rect = Rect::new(0.0, 687.5, 200.0, 47.5);
const RULE: Rgba8 = Rgba8::rgb(58, 66, 68);
/// The room of the figures and the unit, which is crossed out for a missing value, from the upper left corner of
/// the field.
const ROOM: Rect = Rect::new(38.7, 30.0, 50.6, 15.0);
/// From the left edge of the field to the name, and to the end of the unit.
const NAME_X: f32 = 2.0;
const END: f32 = 89.3;
/// The middle of the name, of the figures and of the unit, which stands on their line.
const NAME_Y: f32 = 726.5;
const FIGURES_Y: f32 = 725.4;
const UNIT_Y: f32 = 726.9;

const NAME: Text = Text::new(FaceId::Regular, 12.0, WHITE).left();
const FIGURES: Text = Text::new(FaceId::Regular, 14.5, WHITE).right();
const UNIT: Text = Text::new(FaceId::Regular, 10.5, WHITE).right();

/// Draws both temperatures. At an unusual attitude they go, and with the bar the rules on it.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &FlightDisplay) {
    canvas.layer(LayerId::Annunciation);
    if shown.is_unusual {
        return;
    }
    for field in [OUTSIDE, STANDARD] {
        canvas.fill(Rect::new(field.right(), field.y, 1.0, field.h), RULE);
    }
    let outside = figures(shown.outside.temperatures.outside, false);
    one(canvas, OUTSIDE, "OAT", outside);
    let above = figures(shown.outside.temperatures.above_standard, true);
    one(canvas, STANDARD, "ISA", above);
}

/// The whole degrees as they are written. Zero has no minus.
fn figures(reading: Reading<Celsius>, has_plus: bool) -> Option<String> {
    let degrees = reading.valid()?.0.round() as i32;
    Some(if has_plus {
        format!("{degrees:+}°")
    } else {
        format!("{degrees}°")
    })
}

fn one(canvas: &mut Canvas<'_>, field: Rect, name: &str, figures: Option<String>) {
    canvas.text(pt(field.x + NAME_X, NAME_Y), NAME, name);
    let Some(figures) = figures else {
        let room = Rect::new(field.x + ROOM.x, field.y + ROOM.y, ROOM.w, ROOM.h);
        LOST.field(canvas, room);
        LOST.cross(canvas, room);
        return;
    };
    let end = field.x + END;
    canvas.text(pt(end, UNIT_Y), UNIT, "C");
    let end = end - canvas.width(UNIT, "C") - 0.5;
    canvas.text(pt(end, FIGURES_Y), FIGURES, &figures);
}

#[cfg(test)]
mod tests;
