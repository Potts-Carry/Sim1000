// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The minimum altitude in the window of the references.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-4-28, which shows the whole window, and in
//! #fig-2-51, to about half a unit. How it looks as long as something is missing is assumed.

use sim_glass::{Canvas, FaceId, Rect, Rgba8, Text, pt};
use sim1000_avionics::flight_display::FlightDisplay;
use sim1000_avionics::minimum_altitude::Compensated;
use sim1000_avionics::setup::TemperatureUnit;
use sim1000_avionics::speed_references::Field;

use super::{UNIT, arrows, coloured, under};
use crate::colours::{BLACK, CYAN, LABEL, WHITE};
use crate::flight_display::corner::{EDGE_WIDTH, FIELD, WORDS};
use crate::flight_display::{missing, temperatures};

const RULE: f32 = FIELD.y + 143.0;
/// The middle of the line, where its name begins and where the word ends.
const LINE: f32 = FIELD.y + 157.0;
const NAME: f32 = FIELD.x + 8.5;
const WORD_END: f32 = FIELD.x + 176.5;
/// From the word to the arrows beside it.
const APART: f32 = 5.5;
/// The figures with their unit, and where these end.
const FIGURES: [f32; 2] = [FIELD.x + 218.5, FIELD.x + 288.5];
const FIGURES_END: f32 = FIELD.x + 287.5;
const VALUE: Text = Text::new(FaceId::Regular, 14.0, CYAN).right();
/// The second line, that of the temperature: its middle, where the airport begins, where the temperature
/// begins and ends, and where the altitude ends that is made of it.
const SECOND: f32 = LINE + 24.0;
const AIRPORT: f32 = FIELD.x + 83.0;
const CELSIUS: [f32; 2] = [FIELD.x + 155.0, FIELD.x + 201.5];
const MADE_END: f32 = FIELD.x + 274.0;
/// The middle of the snowflake, how far its arms go, and how far out and how long the twigs on them are.
const FLAKE: f32 = FIELD.x + 286.0;
const ARM: f32 = 8.0;
const TWIG: [f32; 2] = [4.5, 3.0];
const TWIG_WIDTH: f32 = 1.2;

/// Draws the line, with the cursor on this field of the window.
pub(super) fn draw(canvas: &mut Canvas<'_>, display: &FlightDisplay, cursor: Field) {
    let shown = display.settings.minimum;
    let inside = FIELD.w - 2.0 * EDGE_WIDTH;
    canvas.fill(Rect::new(FIELD.x + EDGE_WIDTH, RULE, inside, 1.0), WHITE);
    canvas.text(pt(NAME, LINE), WORDS.coloured(LABEL).left(), "MINS");
    let compensated = shown.and_then(|shown| shown.compensated);
    let word = match shown {
        None => "Off",
        Some(_) if compensated.is_some() => "TEMP COMP",
        Some(_) => "BARO",
    };
    let begin = WORD_END - canvas.width(VALUE, word);
    let colour = coloured(canvas, LINE, [begin, WORD_END], cursor == Field::Minimum);
    canvas.text(pt(WORD_END, LINE), VALUE.coloured(colour), word);
    let feet = [begin - APART, WORD_END + APART];
    let ways = [shown.is_some(), compensated.is_none()];
    arrows(canvas, LINE, feet, ways);
    let figures = shown.map(|minimum| minimum.feet.to_string());
    let colour = if shown.is_none() {
        WHITE
    } else if cursor == Field::MinimumFeet {
        under(canvas, LINE, FIGURES);
        BLACK
    } else {
        CYAN
    };
    feet_at(canvas, [FIGURES_END, LINE], figures.as_deref(), colour);
    if let Some(compensated) = compensated {
        let unit = display.units.temperature;
        second(canvas, &compensated, unit, cursor == Field::MinimumCelsius);
    }
}

/// An altitude in feet, which ends here.
fn feet_at(canvas: &mut Canvas<'_>, [x, y]: [f32; 2], figures: Option<&str>, colour: Rgba8) {
    // The unit stands on the line of the figures.
    let low = y + (VALUE.size - UNIT.size) / 2.0;
    canvas.text(pt(x, low), UNIT.coloured(colour), "FT");
    let end = x - canvas.width(UNIT, "FT") - 1.0;
    match figures {
        Some(figures) => canvas.text(pt(end, y), VALUE.coloured(colour), figures),
        None => missing::draw(canvas, pt(end - 1.0, y), 5, colour),
    }
}

/// The temperature at the destination and what it makes of the altitude. Each click of the crew is a degree
/// Celsius, in which the guide gives the limits, whatever the unit that is shown. Basis of that: assumed.
fn second(canvas: &mut Canvas<'_>, shown: &Compensated, unit: TemperatureUnit, is_here: bool) {
    canvas.text(pt(NAME, SECOND), WORDS.coloured(LABEL).left(), "Temp At");
    let airport = VALUE.coloured(WHITE).left();
    match &shown.air {
        Some(air) => canvas.text(pt(AIRPORT, SECOND), airport, air.airport.as_str()),
        None => missing::draw(canvas, pt(AIRPORT + 43.0, SECOND), 4, WHITE),
    }
    let colour = if is_here {
        under(canvas, SECOND, CELSIUS);
        BLACK
    } else {
        CYAN
    };
    let [_, end] = CELSIUS;
    let low = SECOND + (VALUE.size - UNIT.size) / 2.0;
    let (scale, letter) = temperatures::scale(unit);
    canvas.text(pt(end, low), UNIT.coloured(colour), letter);
    let end = end - canvas.width(UNIT, letter);
    match shown.air.and_then(|air| air.celsius) {
        Some(celsius) => {
            let written = temperatures::written(f64::from(celsius), scale);
            canvas.text(pt(end, SECOND), VALUE.coloured(colour), &written);
        }
        None => missing::draw(canvas, pt(end - 2.0, SECOND), 3, colour),
    }
    let made = shown.feet.map(|feet| feet.to_string());
    feet_at(canvas, [MADE_END, SECOND], made.as_deref(), WHITE);
    if made.is_some() {
        snowflake(canvas);
    }
}

/// The mark of an altitude that is corrected for the temperature.
fn snowflake(canvas: &mut Canvas<'_>) {
    let around = |away: f32, turned: f32| {
        let (sin, cos) = turned.to_radians().sin_cos();
        [FLAKE + away * sin, SECOND - away * cos]
    };
    for arm in 0..6_u8 {
        let turned = f32::from(arm) * 60.0;
        let mut line = |[x, y]: [f32; 2], [to_x, to_y]: [f32; 2]| {
            canvas.line(pt(x, y), pt(to_x, to_y), TWIG_WIDTH, WHITE);
        };
        line(around(0.0, turned), around(ARM, turned));
        let [out, long] = TWIG;
        let [x, y] = around(out, turned);
        for side in [-45.0_f32, 45.0] {
            let (sin, cos) = (turned + side).to_radians().sin_cos();
            line([x, y], [x + long * sin, y - long * cos]);
        }
    }
}

#[cfg(test)]
mod tests;
