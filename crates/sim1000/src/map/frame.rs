// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What frames a map: the ring with the range, and which way is up.

use sim_glass::{Align, Canvas, FaceId, Point, Rect, Rgba8, Text, pt};
use sim1000_avionics::map::{Map, MapRange, Marks, Orientation, RangeUnit, Route};

use super::view::View;
use super::{Field, LOST};
use crate::colours::{AMBER, BLACK, CYAN, WHITE};
use crate::nearest_words::UNREADABLE;

const LINE: f32 = 2.0;
/// The ground of the boxes.
const DARK: Rgba8 = Rgba8::rgb(20, 26, 30);
const ROUND: f32 = 5.0;
/// How far the box with the range reaches beyond the letters.
const BESIDE: f32 = 4.0;
const FIGURE: Text = Text::new(FaceId::Bold, 12.0, CYAN);
const UNIT: Text = Text::new(FaceId::Regular, 9.0, CYAN);
/// The word over a range that the map has chosen by itself. With it the box is so much higher, and the word and the range
/// stand so far above and below its middle, in heights of a box without it. Basis: derived, measured in
/// 02177-03b#fig-5-9.
const BY_ITSELF: &str = "AUTO";
const AUTO: Text = Text::new(FaceId::Bold, 8.5, CYAN);
const TWO_LINES: [f32; 3] = [1.5, 0.34, 0.28];
/// The box with the direction, from the upper left corner of the map.
const UP: [f32; 4] = [0.5, 1.5, 86.0, 16.0];
const UP_WORDS: Text = Text::new(FaceId::Bold, 10.0, CYAN);
const GREY: Rgba8 = Rgba8::rgb(170, 172, 174);
/// The arrow to the north: its corners about its middle, and the letter.
const ARROW: [[f32; 2]; 4] = [[0.0, -19.0], [14.0, 17.5], [0.0, 11.5], [-14.0, 17.5]];
const ARROW_EDGES: [(f32, Rgba8); 2] = [(6.0, GREY), (3.5, Rgba8::rgb(66, 70, 74))];
const ARROW_FILL: Rgba8 = Rgba8::rgb(226, 230, 233);
const LETTER: Text = Text::new(FaceId::Bold, 10.0, BLACK);
/// How much higher the next line of what is missing stands, and how far it stays from the edges.
const NOTE_HIGH: f32 = 16.0;
const NOTE_BESIDE: f32 = 6.0;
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

/// Says what is missing on the map, in smaller letters where it is narrow.
pub(super) fn notes(canvas: &mut Canvas<'_>, field: &Field, map: &Map, lacks: Lacks) {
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
    let mut at = field.notes;
    let room = field.window.w - 2.0 * NOTE_BESIDE;
    for note in notes.into_iter().flatten() {
        let smaller = (room / canvas.width(NOTE, note)).min(1.0);
        canvas.edged_text(at, NOTE.sized(NOTE.size * smaller), BLACK, note);
        at.y -= NOTE_HIGH;
    }
}

/// Draws the ring round the middle of the map.
pub(super) fn ring(canvas: &mut Canvas<'_>, middle: Point, radius: f32) {
    canvas.ring(middle, radius, LINE, WHITE);
}

/// Draws the range in its box, with letters that are so much `smaller` than on a page. Over one that the map has chosen
/// by itself there is a word that says so.
pub(super) fn range(canvas: &mut Canvas<'_>, field: &Field, range: MapRange, is_auto: bool) {
    let (edges, at, runs) = range_box(canvas, field, range, is_auto);
    let [_, over, below] = if is_auto { TWO_LINES } else { [1.0, 0.0, 0.0] };
    canvas.rounded(edges, ROUND, Some(DARK), Some((LINE, WHITE)));
    if is_auto {
        let word = pt(at.x, at.y - over * field.box_high);
        canvas.text(word, AUTO.sized(AUTO.size * field.letters), BY_ITSELF);
    }
    canvas.runs(
        pt(at.x, at.y + below * field.box_high),
        Align::Centre,
        &runs.each_ref().map(|(s, w)| (*s, w.as_str())),
    );
}

fn range_box(
    canvas: &mut Canvas<'_>,
    field: &Field,
    range: MapRange,
    is_auto: bool,
) -> (Rect, Point, [(Text, String); 2]) {
    let (figure, unit) = written(range);
    let smaller = |text: Text| text.sized(text.size * field.letters);
    let runs = [(smaller(FIGURE), figure), (smaller(UNIT), unit.to_owned())];
    let wide: f32 = runs
        .iter()
        .map(|(its, word)| canvas.width(*its, word))
        .sum();
    let wide = wide.max(if is_auto {
        canvas.width(smaller(AUTO), BY_ITSELF)
    } else {
        0.0
    });
    let wide = wide + 2.0 * BESIDE;
    let at = match field.range {
        Stands::About(at) => at,
        Stands::From(left) => pt(left.x + wide / 2.0, left.y),
    };
    let [higher, _, _] = if is_auto { TWO_LINES } else { [1.0, 0.0, 0.0] };
    (Rect::centred(at, wide, field.box_high * higher), at, runs)
}

/// Areas occupied by the fixed frame labels and north arrow that waypoint plates avoid.
pub(super) fn kept_clear(canvas: &mut Canvas<'_>, field: &Field, map: &Map) -> Vec<Rect> {
    let mut kept = vec![range_box(canvas, field, map.range, map.is_auto).0];
    if field.disc.is_none() && map.tells_directions() {
        let [x, y, wide, high] = UP;
        let window = field.window;
        kept.push(Rect::new(window.x + x, window.y + y, wide, high));
        let [north_x, north_y, size] = field.north;
        let middle = pt(window.x + north_x, window.y + north_y);
        let reach = 21.0 * size;
        kept.push(Rect::centred(middle, 2.0 * reach, 2.0 * reach));
    }
    kept
}

/// Where a box stands whose width goes by its words.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Stands {
    /// Its middle is there.
    About(Point),
    /// The middle of its left edge is.
    From(Point),
}

/// Draws the edge of a map that lies on something else.
pub(super) fn edge(canvas: &mut Canvas<'_>, window: Rect) {
    canvas.frame(window, 1.0, GREY);
}

/// Draws which way is up in the upper left corner of the map, and the `arrow` to the north: where its middle is from
/// that corner, and how much smaller it is than on a page. While the crew points at something the arrow is there alone:
/// 02177-03b#fig-5-10.
pub(super) fn orientation(
    canvas: &mut Canvas<'_>,
    [north_x, north_y, size]: [f32; 3],
    view: &View,
    up: Option<Orientation>,
) {
    let window = view.window;
    if let Some(up) = up {
        let [x, y, wide, high] = UP;
        let field = Rect::new(window.x + x, window.y + y, wide, high);
        canvas.rounded(field, ROUND, Some(DARK), Some((1.0, GREY)));
        canvas.text(field.centre(), UP_WORDS, up.label());
    }
    let middle = pt(window.x + north_x, window.y + north_y);
    let (sin, cos) = view.turned(0.0).sin_cos();
    let corners = ARROW.map(|corner| {
        let [x, y] = corner.map(|part| part * size);
        pt(middle.x + x * cos - y * sin, middle.y + x * sin + y * cos)
    });
    for (width, colour) in ARROW_EDGES {
        canvas.outline(&corners, width * size, colour);
    }
    canvas.polygon(&corners, ARROW_FILL);
    canvas.text(middle, LETTER.sized(LETTER.size * size), "N");
}
