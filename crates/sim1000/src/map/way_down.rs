// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The way down on a map: where it begins and ends, and the altitudes at which the points of the plan are to be crossed.
//!
//! Places, sizes and colours are derived: measured in the pictures of 02177-03b#tab-5-3 and 02177-03b#tab-5-10, scaled so
//! that the letters are as high as those of the labels beside them.

use sim_glass::{Align, Canvas, FaceId, Point, Rect, Rgba8, Text, pt};
use sim1000_avionics::map::{Map, Route};
use sim1000_avionics::vertical_navigation::{Constraint, ConstraintKind};

use super::route::plate;
use super::view::View;
use crate::colours::{BLACK, CYAN, WHITE};
use crate::plan_list::altitude;

/// The ring where the way down begins or ends: how far it goes outwards and inwards.
const RING: [f32; 2] = [5.5, 3.2];
/// Its word: where that begins, from the middle of the ring to its own, and how high it is.
const WORD_AT: [f32; 2] = [4.0, 10.0];
const WORD_HIGH: f32 = 12.0;
const WORD: Text = Text::new(FaceId::Bold, 10.0, WHITE);
/// The box with an altitude: where its lower right corner lies from the point, how high it is, how far it reaches beyond
/// the letters, its corners and its edge.
const BOX_AT: [f32; 2] = [-6.0, -5.0];
const BOX_HIGH: f32 = 24.0;
const BOX_BESIDE: f32 = 6.0;
const ROUND: f32 = 3.0;
const EDGE: f32 = 1.5;
const GROUND: Rgba8 = Rgba8::rgb(20, 26, 30);
/// Its tail to the point: how far from the lower right corner it begins, along the foot and up the side.
const TAIL: [f32; 2] = [9.0, 5.0];
const FIGURES: Text = Text::new(FaceId::Bold, 10.0, CYAN);
const UNIT: Text = FIGURES.sized(7.0);
/// The line above or below an altitude: how far from the middle of the letters, and how thick.
const BAR: [f32; 2] = [8.0, 1.5];

/// A place where the way down begins or ends, with its word and where that stands.
type Turn = (Point, Option<(&'static str, Rect)>);

/// Those that are on the map. A word has no room where one of the `labels` of the plan or the other word stands.
fn turns(
    canvas: &mut Canvas<'_>,
    view: &View,
    route: &Route,
    labels: &[Rect],
) -> impl Iterator<Item = Turn> + use<> {
    let mut taken = labels.to_vec();
    let mut seen = Vec::new();
    for (spot, word) in [(route.top, "TOD"), (route.bottom, "BOD")] {
        let at = spot.and_then(|spot| view.at(spot));
        if let Some(at) = at.filter(|at| view.shows(*at, 40.0)) {
            let [x, y] = WORD_AT;
            let wide = canvas.width(WORD, word);
            let field = Rect::new(at.x + x, at.y + y - WORD_HIGH / 2.0, wide, WORD_HIGH);
            let is_free = !taken.iter().any(|other| overlap(other, &field));
            let has_room = view.has_room(field) && is_free;
            seen.push((at, has_room.then_some((word, field))));
            taken.push(field);
        }
    }
    seen.into_iter()
}

/// The fields of the labels of the `route`.
fn labels(canvas: &mut Canvas<'_>, view: &View, route: &Route) -> Vec<Rect> {
    let labels = route.points.iter().filter_map(|point| {
        let (plate, _) = plate(canvas, view.at(point.at)?, point)?;
        Some(plate)
    });
    labels.collect()
}

/// Draws the places where it begins and ends.
pub(super) fn draw(canvas: &mut Canvas<'_>, view: &View, route: &Route) {
    let labels = labels(canvas, view, route);
    for (at, word) in turns(canvas, view, route, &labels) {
        let [ring, middle] = RING;
        canvas.disc(at, ring, WHITE);
        canvas.disc(at, middle, BLACK);
        if let Some((word, field)) = word {
            canvas.edged_text(field.centre(), WORD, BLACK, word);
        }
    }
}

/// The fields of everything that is written for the `route`, but for the altitudes.
pub(super) fn words(canvas: &mut Canvas<'_>, view: &View, route: &Route) -> Vec<Rect> {
    let mut fields = labels(canvas, view, route);
    let turns = turns(canvas, view, route, &fields);
    fields.extend(turns.filter_map(|(_, word)| Some(word?.1)));
    fields
}

/// An altitude beside the point that is to be crossed at it.
#[derive(Debug)]
pub(super) struct Callout<'a> {
    /// The point on the screen.
    at: Point,
    /// The box with the altitude.
    pub(super) field: Rect,
    constraint: &'a Constraint,
}

/// The altitudes that stand on the `map`: that of the active leg and then those of the others in their order, as long as
/// none covers another one or one of the `words`.
pub(super) fn callouts<'a>(
    canvas: &mut Canvas<'_>,
    (view, map): (&View, &Map),
    route: &'a Route,
    words: &[Rect],
) -> Vec<Callout<'a>> {
    let mut callouts: Vec<Callout<'a>> = Vec::new();
    for is_active in [true, false] {
        for point in route.points.iter().filter(|its| its.is_active == is_active) {
            let constraint = point.constraint.as_ref();
            let Some(constraint) = constraint.filter(|its| map.callouts.has(its)) else {
                continue;
            };
            let Some(at) = view.at(point.at).filter(|at| view.shows(*at, 100.0)) else {
                continue;
            };
            let field = field(canvas, at, constraint);
            let mut others = callouts.iter().map(|its| &its.field).chain(words);
            if view.has_room(field) && !others.any(|other| overlap(other, &field)) {
                callouts.push(Callout {
                    at,
                    field,
                    constraint,
                });
            }
        }
    }
    callouts
}

/// Whether two fields have a place in common.
pub(super) fn overlap(one: &Rect, other: &Rect) -> bool {
    one.x < other.right()
        && other.x < one.right()
        && one.y < other.bottom()
        && other.y < one.bottom()
}

fn field(canvas: &mut Canvas<'_>, at: Point, constraint: &Constraint) -> Rect {
    let (figures, unit) = altitude::written(constraint.altitude);
    let wide = canvas.width(FIGURES, &figures) + canvas.width(UNIT, unit) + 2.0 * BOX_BESIDE;
    let [x, y] = BOX_AT;
    Rect::new(at.x + x - wide, at.y + y - BOX_HIGH, wide, BOX_HIGH)
}

impl Callout<'_> {
    /// Draws it: cyan if the way down leads there and white if not, as in the list of the plan.
    pub(super) fn draw(&self, canvas: &mut Canvas<'_>) {
        let Self {
            at,
            field,
            constraint,
        } = self;
        let [along, up] = TAIL;
        let tail = [
            pt(field.right() - along, field.bottom()),
            pt(field.right(), field.bottom() - up),
            *at,
        ];
        canvas.polygon(&tail, WHITE);
        canvas.rounded(*field, ROUND, Some(GROUND), Some((EDGE, WHITE)));
        let colour = match constraint.kind {
            ConstraintKind::Own | ConstraintKind::Designated => CYAN,
            ConstraintKind::Published => WHITE,
        };
        let (figures, unit) = altitude::written(constraint.altitude);
        let letters = field.inset(BOX_BESIDE);
        let end = pt(letters.right(), field.centre().y);
        let runs = [
            (FIGURES.coloured(colour), figures.as_str()),
            (UNIT.coloured(colour), unit),
        ];
        canvas.runs(end, Align::Right, &runs);
        let [away, thick] = BAR;
        for (is_there, y) in constraint.bounds.into_iter().zip([-away, away]) {
            if is_there {
                let middle = pt(letters.centre().x, end.y + y);
                canvas.fill(Rect::centred(middle, letters.w, thick), colour);
            }
        }
        if constraint.is_barred {
            altitude::barred(canvas, end, letters.w);
        }
    }
}
