// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The temperature of the air outside at the lower left, and right of it its difference from the standard. In
//! reversion they stand right of the engine strip, the one over the other.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-2-31, which has the original size, to about half
//! a unit. That of a value that is missing comes from the picture in 02177-03b#tab-1-1. The figure leaves the
//! field of the difference empty; that it is written like the temperature is assumed. Those of reversion are
//! measured in #fig-1-6 and #fig-3-18, to about two units.

use sim_glass::{Canvas, FaceId, LayerId, Point, Rect, Rgba8, Text, pt};
use sim1000_avionics::flight_display::FlightDisplay;
use sim1000_avionics::setup::TemperatureUnit;

use crate::colours::{LOST, WHITE};
use crate::multi_function_display::engine_strip;

/// The field of each, with the thin rule at its right.
const OUTSIDE: Rect = Rect::new(0.0, 687.5, 99.0, 47.5);
const STANDARD: Rect = Rect::new(100.0, 687.5, 99.0, 47.5);
const RULE: Rgba8 = Rgba8::rgb(44, 49, 53);
/// The field of both beside the engine strip, and how far the upper line stands over the lower one.
const BESIDE: Rect = Rect::new(engine_strip::FIELD.w + 0.5, 687.5, 99.0, 47.5);
const UPPER: f32 = 28.5;
/// The room of the figures and the unit, which is crossed out for a missing value, from the upper left corner of
/// the field.
const ROOM: Rect = Rect::new(38.7, 30.0, 50.6, 15.0);
/// From the left edge of the field to the name, and to the end of the unit.
const NAME_X: f32 = 2.0;
const END: f32 = 89.3;
/// The same end in reversion while the window of the left bearing pointer is open, which reaches as far as there.
/// Basis: assumed; no figure shows both.
const CLOSER: f32 = 78.0;
/// The middle of the name, of the figures and of the unit, which stands on their line, from its upper edge.
const NAME_Y: f32 = 39.0;
const FIGURES_Y: f32 = 37.9;
const UNIT_Y: f32 = 39.4;

const NAME: Text = Text::new(FaceId::Regular, 12.0, WHITE).left();
const FIGURES: Text = Text::new(FaceId::Regular, 14.5, WHITE).right();
const UNIT: Text = Text::new(FaceId::Regular, 10.5, WHITE).right();

/// The field of both temperatures.
pub(super) const fn field(shown: &FlightDisplay) -> Rect {
    if shown.engine.is_some() {
        return BESIDE;
    }
    Rect::new(
        OUTSIDE.x,
        OUTSIDE.y,
        STANDARD.x + STANDARD.w + 1.0,
        OUTSIDE.h,
    )
}

/// Draws both temperatures. At an unusual attitude they go, and with the bar the rules on it.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &FlightDisplay) {
    canvas.layer(LayerId::Annunciation);
    if shown.is_unusual {
        return;
    }
    let (places, end) = if shown.engine.is_some() {
        let [left, _] = shown.stations.pointers;
        let end = if left.is_some() { CLOSER } else { END };
        let places = [pt(BESIDE.x, BESIDE.y - UPPER), pt(BESIDE.x, BESIDE.y)];
        (places, end)
    } else {
        for field in [OUTSIDE, STANDARD] {
            canvas.fill(Rect::new(field.right(), field.y, 1.0, field.h), RULE);
        }
        ([OUTSIDE, STANDARD].map(|field| pt(field.x, field.y)), END)
    };
    let [at_outside, at_standard] = places.map(|at| (at, end));
    let temperatures = shown.outside.temperatures;
    let ([freezing, step], unit) = scale(shown.units.temperature);
    let outside = temperatures.outside.valid();
    let outside = outside.map(|outside| written(outside.0, [freezing, step]));
    one(canvas, at_outside, "OAT", (outside, unit));
    let above = temperatures.above_standard.valid();
    let above = above_standard(above.map(|above| above.0), shown.units.temperature);
    one(canvas, at_standard, "ISA", above);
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

/// Draws one in the field with its left upper corner `at` this point, where the unit has this `end`.
fn one(
    canvas: &mut Canvas<'_>,
    (at, end): (Point, f32),
    name: &str,
    (figures, unit): (Option<String>, &str),
) {
    canvas.text(pt(at.x + NAME_X, at.y + NAME_Y), NAME, name);
    let Some(figures) = figures else {
        let room = Rect::new(at.x + ROOM.x, at.y + ROOM.y, ROOM.w - (END - end), ROOM.h);
        LOST.field(canvas, room);
        LOST.cross(canvas, room);
        return;
    };
    let end = at.x + end;
    canvas.text(pt(end, at.y + UNIT_Y), UNIT, unit);
    let end = end - canvas.width(UNIT, unit) - 0.5;
    canvas.text(pt(end, at.y + FIGURES_Y), FIGURES, &figures);
}

#[cfg(test)]
mod tests;
