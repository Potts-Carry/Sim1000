// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The round gauge for the speed of the engine.

use sim_glass::{Canvas, FaceId, Point, Rect, Rgba8, Text, pt};
use sim1000_avionics::engine_strip::Pointer;

use super::{Scale, colour, cross};
use crate::colours::WHITE;

pub(super) const FIELD: Rect = Rect::new(5.0, 63.0, 144.0, 107.0);
const CENTRE: Point = pt(77.1, 127.4);
/// The middle of the bands, and their width.
const RADIUS: f32 = 58.5;
const WIDTH: f32 = 4.8;
/// The thin line outside, and how far the ticks at its ends reach in.
const OUTSIDE: f32 = 63.4;
const TICKS: f32 = 50.0;
/// How far the scale runs to either side of straight up, in degrees.
const HALF: f32 = 112.8;
/// The head of the pointer, as far from the centre: its tip, where it is widest and where it ends.
const HEAD: [f32; 3] = [56.0, 48.0, 42.0];
const HUB: Rgba8 = Rgba8::rgb(48, 48, 48);
const LINE: f32 = 1.0;
const ENDS: Text = Text::new(FaceId::Regular, 8.2, WHITE);
const FIGURES: Text = Text::new(FaceId::Regular, 20.0, WHITE);

/// Draws the gauge.
pub(super) fn draw(canvas: &mut Canvas<'_>, scale: &Scale, speed: Pointer) {
    let turned = |value: f32| ((2.0 * scale.along(value) - 1.0) * HALF).to_radians();
    let [low, high] = scale.ends;
    let between = |from: f32, to: f32| [turned(from), turned(to) - turned(from)];
    for band in &scale.bands {
        let arc = between(band.from, band.to);
        canvas.arc(CENTRE, RADIUS, arc, WIDTH, colour(band.part));
    }
    canvas.arc(CENTRE, OUTSIDE, between(low, high), LINE, WHITE);
    for end in scale.ends {
        let [from, to] = [TICKS, OUTSIDE].map(|radius| away(turned(end), radius, 0.0));
        canvas.line(from, to, LINE, WHITE);
    }
    canvas.disc(CENTRE, 6.5, HUB);
    if let Some(at) = speed.at.filter(|_| !speed.is_dark) {
        let turned = turned(at);
        let [tip, wide, foot] = HEAD;
        canvas.line(CENTRE, away(turned, foot + 1.0, 0.0), 1.6, WHITE);
        let head = [
            (tip, 0.0),
            (wide, 5.0),
            (foot, 1.0),
            (foot, -1.0),
            (wide, -5.0),
        ];
        let head = head.map(|(radius, right)| away(turned, radius, right));
        canvas.polygon(&head, WHITE);
        // Whole tens. Basis: assumed; no original has another figure in the last place than 0.
        let tens = (at.max(0.0) / 10.0).round() * 10.0;
        canvas.text(pt(76.5, 158.6), FIGURES, &format!("{tens:.0}"));
    }
    canvas.text(pt(76.5, 136.0), ENDS, "RPM");
    canvas.text(pt(18.0, 160.6), ENDS, &format!("{low:.0}"));
    canvas.text(pt(134.8, 160.6), ENDS, &format!("{high:.0}"));
    if speed.at.is_none() {
        cross(canvas, FIELD);
    }
}

/// The place so far from the centre in this direction, clockwise from straight up, and so far to its
/// right.
fn away(turned: f32, radius: f32, right: f32) -> Point {
    let (sin, cos) = turned.sin_cos();
    pt(
        CENTRE.x + radius * sin + right * cos,
        CENTRE.y - radius * cos + right * sin,
    )
}
