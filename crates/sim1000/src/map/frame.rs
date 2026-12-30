// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What frames a map: the ring with the range, and which way is up.

use sim_glass::{Align, Canvas, FaceId, Point, Rect, Rgba8, Text, pt};
use sim1000_avionics::map::{Map, MapRange, Marks, Orientation, RangeUnit, Route};

use super::view::View;
use super::{LOST, RADIUS};
use crate::colours::{AMBER, BLACK, CYAN, WHITE};
use crate::nearest_words::UNREADABLE;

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
/// What is missing on the map stands above its lower edge, one line over the other.
const NOTES_ABOVE: f32 = 16.0;
const NOTE_HIGH: f32 = 16.0;
const NOTE: Text = Text::new(FaceId::Regular, 11.0, AMBER);

/// A range in figures, and the unit behind them.
pub(crate) fn written(range: MapRange) -> (String, &'static str) {
    let unit = match range.unit() {
        RangeUnit::Feet => "FT",
        RangeUnit::NauticalMiles => "NM",
    };
    (range.figure().to_string(), unit)
}

/// What the map lacks of the symbols and of the flight plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Lacks {
    /// There are more than have room.
    pub(super) is_cut: bool,
    /// The flight plan is not there to its end.
    pub(super) is_plan_cut: bool,
    /// The database could not be read.
    pub(super) has_failed: bool,
}

impl Lacks {
    /// What these lists lack.
    pub(super) fn of(marks: &Marks, route: &Route) -> Self {
        Self {
            is_cut: marks.is_cut(),
            is_plan_cut: route.pieces.is_cut || route.points.is_cut,
            has_failed: marks.has_failed(),
        }
    }
}

/// Says what is missing on the map in this `window`.
pub(super) fn notes(canvas: &mut Canvas<'_>, window: Rect, map: &Map, lacks: Lacks) {
    // Without that a map about the aircraft is not there at all.
    let is_lost = map.at.either().is_none();
    let notes = [
        is_lost.then_some(LOST),
        lacks
            .is_plan_cut
            .then_some("FLIGHT PLAN NOT SHOWN TO ITS END"),
        lacks.is_cut.then_some("NOT ALL SYMBOLS SHOWN"),
        lacks.has_failed.then_some(UNREADABLE),
    ];
    let mut at = pt(window.centre().x, window.bottom() - NOTES_ABOVE);
    for note in notes.into_iter().flatten() {
        canvas.edged_text(at, NOTE, BLACK, note);
        at.y -= NOTE_HIGH;
    }
}

/// Draws the ring round the middle of the map.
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
