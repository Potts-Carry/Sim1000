// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The temperature of the air outside at the lower left, and right of it its difference from the standard.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-2-31, which has the original size, to about half
//! a unit. That of a value that is missing comes from the picture in 02177-03b#tab-1-1. The figure leaves the
//! field of the difference empty; that it is written like the temperature is assumed.

use sim_glass::{Canvas, FaceId, LayerId, Rect, Rgba8, Text, pt};
use sim1000_avionics::flight_display::FlightDisplay;
use sim1000_avionics::setup::TemperatureUnit;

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
    let temperatures = shown.outside.temperatures;
    let ([freezing, step], unit) = scale(shown.units.temperature);
    let outside = temperatures.outside.valid();
    let outside = outside.map(|outside| written(outside.0, [freezing, step]));
    one(canvas, OUTSIDE, "OAT", (outside, unit));
    let above = temperatures.above_standard.valid();
    let above = above_standard(above.map(|above| above.0), shown.units.temperature);
    one(canvas, STANDARD, "ISA", above);
}

/// So many degrees Celsius above the standard as they are written in this unit, and its letter.
pub(crate) fn above_standard(
    celsius: Option<f64>,
    unit: TemperatureUnit,
) -> (Option<String>, &'static str) {
    // A difference has the larger steps of the other scale and not its other zero.
    let ([_, step], letter) = scale(unit);
    let figures = celsius.map(|celsius| format!("{:+}°", whole(celsius, [0.0, step])));
    (figures, letter)
}

/// What the scale of this unit has at the freezing point, how many degrees it has for one of Celsius, and its
/// letter.
pub(super) const fn scale(unit: TemperatureUnit) -> ([f64; 2], &'static str) {
    match unit {
        TemperatureUnit::Celsius => ([0.0, 1.0], "C"),
        TemperatureUnit::Fahrenheit => ([32.0, 1.8], "F"),
    }
}

/// The whole degrees on this scale.
fn whole(celsius: f64, [freezing, step]: [f64; 2]) -> i32 {
    (celsius * step + freezing).round() as i32
}

/// The same as they are written. Zero has no minus.
pub(super) fn written(celsius: f64, scale: [f64; 2]) -> String {
    format!("{}°", whole(celsius, scale))
}

fn one(canvas: &mut Canvas<'_>, field: Rect, name: &str, (figures, unit): (Option<String>, &str)) {
    canvas.text(pt(field.x + NAME_X, NAME_Y), NAME, name);
    let Some(figures) = figures else {
        let room = Rect::new(field.x + ROOM.x, field.y + ROOM.y, ROOM.w, ROOM.h);
        LOST.field(canvas, room);
        LOST.cross(canvas, room);
        return;
    };
    let end = field.x + END;
    canvas.text(pt(end, UNIT_Y), UNIT, unit);
    let end = end - canvas.width(UNIT, unit) - 0.5;
    canvas.text(pt(end, FIGURES_Y), FIGURES, &figures);
}

#[cfg(test)]
mod tests;
