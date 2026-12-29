// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The wind in its box at the upper left of the compass, in the form that the crew has chosen.
//!
//! Places, sizes and the shape of the arrow are derived: measured in 02177-03b#fig-2-32, which has the
//! original size, to about half a unit.

use avionics_base::readings::{Bearing, Knots};
use sim_glass::{Align, Canvas, FaceId, LayerId, Point, Rect, Rgba8, Text, pt};
use sim1000_avionics::flight_display::FlightDisplay;
use sim1000_avionics::wind_box::{Form, Wind};

use crate::colours::WHITE;
use crate::{direction, placed};

pub(super) const FIELD: Rect = Rect::new(243.0, 455.3, 88.0, 56.0);
const ROUND: f32 = 5.0;
const GROUND: Rgba8 = Rgba8::rgb(55, 57, 55);
/// Below this speed, which is written as zero, there is no direction. Basis: assumed.
const CALM_KT: f64 = 0.5;
/// The arrow: half its length, half its thickness, and the length and half the width of its head.
const HALF: f32 = 11.9;
const THIN: f32 = 1.2;
const HEAD: [f32; 2] = [7.5, 5.6];

const FIGURES: Text = Text::new(FaceId::Regular, 14.5, WHITE);
/// The same where there are more of them.
const SMALLER: Text = Text::new(FaceId::Regular, 13.4, WHITE);
const UNIT: Text = Text::new(FaceId::Regular, 10.5, WHITE);

/// A place in the box.
fn at(x: f32, y: f32) -> Point {
    pt(FIELD.x + x, FIELD.y + y)
}

/// Draws the box, if the crew wants it. At an unusual attitude it goes.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &FlightDisplay) {
    let Some(its) = shown.outside.wind.filter(|_| !shown.is_unusual) else {
        return;
    };
    canvas.layer(LayerId::Annunciation);
    canvas.rounded(FIELD, ROUND, Some(GROUND), None);
    let Some(wind) = its.wind else {
        canvas.text(at(44.0, 18.0), SMALLER, "NO WIND");
        canvas.text(at(44.0, 37.3), SMALLER, "DATA");
        return;
    };
    let (wind, colour) = placed::coloured(wind, WHITE);
    let [figures, smaller, unit] =
        [FIGURES, SMALLER, UNIT].map(|text| text.coloured(colour).left());
    match its.form {
        Form::Parts => parts(canvas, &wind, colour),
        Form::Speed => {
            blowing(canvas, &wind, colour);
            canvas.text(at(38.5, 28.2), figures, &whole(wind.speed));
        }
        Form::Whole => {
            blowing(canvas, &wind, colour);
            let runs = [
                (smaller, &*comes(wind.from)),
                (unit, direction::letter(shown.units.north)),
            ];
            canvas.runs(at(35.8, 17.9), Align::Left, &runs);
            let speed = whole(wind.speed);
            canvas.text(at(35.8, 37.8), smaller, &speed);
            let end = 35.8 + canvas.width(smaller, &speed) + 1.0;
            canvas.text(at(end, 39.3), unit, "KT");
        }
    }
}

/// The part along the nose with its figures below, and the one across with its figures beside it.
fn parts(canvas: &mut Canvas<'_>, wind: &Wind, colour: Rgba8) {
    let centre = at(19.0, 19.0);
    if wind.ahead.0.abs() >= CALM_KT {
        arrow(canvas, centre, [0.0, wind.ahead.0], colour);
    }
    if wind.right.0.abs() >= CALM_KT {
        arrow(canvas, centre, [wind.right.0, 0.0], colour);
    }
    let figures = FIGURES.coloured(colour).left();
    canvas.text(at(8.2, 43.0), figures, &whole(wind.ahead));
    canvas.text(at(34.3, 18.8), figures, &whole(wind.right));
}

/// The one arrow of the whole wind.
fn blowing(canvas: &mut Canvas<'_>, wind: &Wind, colour: Rgba8) {
    if wind.speed.0 >= CALM_KT {
        let to = [wind.right.0, wind.ahead.0];
        arrow(canvas, at(21.7, 28.5), to, colour);
    }
}

/// An arrow about this centre to where a wind carries that has these parts to the right and ahead.
fn arrow(canvas: &mut Canvas<'_>, centre: Point, [right, ahead]: [f64; 2], colour: Rgba8) {
    let long = right.hypot(ahead);
    let (x, y) = ((right / long) as f32, (-ahead / long) as f32);
    let place = |along: f32, aside: f32| {
        pt(
            centre.x + along * x - aside * y,
            centre.y + along * y + aside * x,
        )
    };
    let [head, wide] = HEAD;
    let neck = HALF - head;
    let shaft = [
        place(-HALF, -THIN),
        place(neck, -THIN),
        place(neck, THIN),
        place(-HALF, THIN),
    ];
    canvas.polygon(&shaft, colour);
    let tip = [place(HALF, 0.0), place(neck, wide), place(neck, -wide)];
    canvas.polygon(&tip, colour);
}

/// A speed in whole knots, whichever way it goes.
fn whole(speed: Knots) -> String {
    format!("{:.0}", speed.0.abs())
}

/// From where it comes, in whole degrees from 1 to 360.
fn comes(from: Bearing) -> String {
    let whole = from.0.round() as i32;
    let whole = if whole == 0 { 360 } else { whole };
    direction::figures(u16::try_from(whole).ok())
}

#[cfg(test)]
mod tests;
