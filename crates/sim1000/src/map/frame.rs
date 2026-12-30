// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What frames a map: the ring with the range, and which way is up.

use sim_glass::{Align, Canvas, FaceId, Point, Rect, Rgba8, Text, pt};
use sim1000_avionics::map::{MapRange, Orientation, RangeUnit};

use super::RADIUS;
use super::view::View;
use crate::colours::{BLACK, CYAN, WHITE};

const LINE: f32 = 2.0;
/// The ground of the boxes.
const DARK: Rgba8 = Rgba8::rgb(20, 26, 30);
const ROUND: f32 = 5.0;
/// The range stands on the ring to the upper left, so far from its middle. Its box is so high, and reaches so far
/// beyond the letters.
const TO_THE_BOX: [f32; 2] = [-129.0, -124.0];
const BOX_HIGH: f32 = 22.0;
const BESIDE: f32 = 4.0;
const FIGURE: Text = Text::new(FaceId::Bold, 12.0, CYAN);
const UNIT: Text = Text::new(FaceId::Regular, 9.0, CYAN);
/// The box with the direction, from the upper left corner of the map.
const UP: [f32; 4] = [0.5, 1.5, 86.0, 16.0];
const UP_WORDS: Text = Text::new(FaceId::Bold, 10.0, CYAN);
const GREY: Rgba8 = Rgba8::rgb(170, 172, 174);
/// The arrow to the north: its middle from the upper left corner of the map, its corners about that, and the letter.
const NORTH: [f32; 2] = [25.0, 44.0];
const ARROW: [[f32; 2]; 4] = [[0.0, -19.0], [14.0, 17.5], [0.0, 11.5], [-14.0, 17.5]];
const ARROW_EDGES: [(f32, Rgba8); 2] = [(6.0, GREY), (3.5, Rgba8::rgb(66, 70, 74))];
const ARROW_FILL: Rgba8 = Rgba8::rgb(226, 230, 233);
const LETTER: Text = Text::new(FaceId::Bold, 10.0, BLACK);

/// A range in figures, and the unit behind them.
pub(crate) fn written(range: MapRange) -> (String, &'static str) {
    let unit = match range.unit() {
        RangeUnit::Feet => "FT",
        RangeUnit::NauticalMiles => "NM",
    };
    (range.figure().to_string(), unit)
}

/// Draws the ring about the aircraft.
pub(super) fn ring(canvas: &mut Canvas<'_>, middle: Point) {
    canvas.ring(middle, RADIUS, LINE, WHITE);
}

/// Draws the range on it.
pub(super) fn range(canvas: &mut Canvas<'_>, middle: Point, range: MapRange) {
    let (figure, unit) = written(range);
    let wide = canvas.width(FIGURE, &figure) + canvas.width(UNIT, unit);
    let [x, y] = TO_THE_BOX;
    let at = pt(middle.x + x, middle.y + y);
    let field = Rect::centred(at, wide + 2.0 * BESIDE, BOX_HIGH);
    canvas.rounded(field, ROUND, Some(DARK), Some((LINE, WHITE)));
    let runs = [(FIGURE, figure.as_str()), (UNIT, unit)];
    canvas.runs(at, Align::Centre, &runs);
}

/// Draws which way is up, and the arrow to the north, in the upper left corner of the map.
pub(super) fn orientation(canvas: &mut Canvas<'_>, view: &View, up: Orientation) {
    let window = view.window;
    let [x, y, wide, high] = UP;
    let field = Rect::new(window.x + x, window.y + y, wide, high);
    canvas.rounded(field, ROUND, Some(DARK), Some((1.0, GREY)));
    canvas.text(field.centre(), UP_WORDS, up.label());
    let [x, y] = NORTH;
    let middle = pt(window.x + x, window.y + y);
    let (sin, cos) = view.turned(0.0).sin_cos();
    let corners =
        ARROW.map(|[x, y]| pt(middle.x + x * cos - y * sin, middle.y + x * sin + y * cos));
    for (width, colour) in ARROW_EDGES {
        canvas.outline(&corners, width, colour);
    }
    canvas.polygon(&corners, ARROW_FILL);
    canvas.text(pt(middle.x, middle.y), LETTER, "N");
}
