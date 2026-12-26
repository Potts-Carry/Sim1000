// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window with the active flight plan, at the lower right.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-5-40, which has as many pixels as the window has
//! units.

use sim_glass::{Align, Canvas, FaceId, Rect, Rgba8, Text, pt};
use sim1000_avionics::flight_display::PLAN_LINES;
use sim1000_avionics::plan_list::{ActiveLines, Line, PlanList, Point, Stands};

use super::corner::{self, EDGE_WIDTH, FIELD};
use crate::colours::{CYAN, MAGENTA, WHITE};

/// The name of the plan, and the line below it.
const NAME: [f32; 2] = [FIELD.x + 43.0, FIELD.y + 37.0];
const RULE: f32 = FIELD.y + 50.0;
/// The names of the two columns: their middle, and how far down.
const DTK_X: f32 = FIELD.x + 187.0;
const DIS_X: f32 = FIELD.x + 267.0;
const NAMES: f32 = FIELD.y + 61.5;
/// The middle of the first line, and from one to the next.
const FIRST: f32 = FIELD.y + 81.0;
const PITCH: f32 = 29.0;
/// Where a heading begins, how far it goes at most, and where a point begins.
const HEADING_X: f32 = FIELD.x + 19.0;
const HEADING_W: f32 = BAR_X - 6.0 - HEADING_X;
const POINT_X: f32 = FIELD.x + 30.0;
/// The right edges of the course and of the distance.
const COURSE_X: f32 = FIELD.x + 213.0;
const DISTANCE_X: f32 = FIELD.x + 289.5;
/// The bracket of the active leg: its left edge, how wide it is, and where it ends at the right.
const BRACKET: [f32; 3] = [FIELD.x + 3.0, 5.0, FIELD.x + 19.0];
/// The head of its arrow: where it begins, and half its height.
const HEAD: [f32; 2] = [FIELD.x + 12.0, 6.5];
/// The scroll bar: its middle, its upper and its lower end, how wide its thumb is and how high at least.
const BAR_X: f32 = FIELD.x + 294.5;
const BAR: [f32; 2] = [FIELD.y + 74.0, FIELD.y + 205.0];
const THUMB: [f32; 2] = [5.0, 13.0];

/// Where a point can be entered, and what stands for a course and a distance that nobody knows or needs.
const ROOM: &str = "______";
const NO_COURSE: &str = "___";
const NO_DISTANCE: &str = "____";

const BAR_COLOUR: Rgba8 = Rgba8::rgb(180, 186, 188);
const LARGE: Text = Text::new(FaceId::Regular, 15.0, CYAN).left();
const VALUE: Text = Text::new(FaceId::Regular, 12.5, WHITE);
const UNIT: Text = VALUE.sized(9.5);

/// Draws the window over the display.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &PlanList<PLAN_LINES>) {
    corner::draw(canvas, "Flight Plan");
    let [x, y] = NAME;
    canvas.text(pt(x, y), LARGE, &name(shown));
    let rule = Rect::new(FIELD.x + EDGE_WIDTH, RULE, FIELD.w - 2.0 * EDGE_WIDTH, 1.0);
    canvas.fill(rule, WHITE);
    canvas.text(pt(DTK_X, NAMES), VALUE, "DTK");
    canvas.text(pt(DIS_X, NAMES), VALUE, "DIS");
    let mut y = FIRST;
    for line in shown.lines.iter().flatten() {
        match line {
            Line::Heading {
                name,
                airport,
                runway,
            } => {
                // The original has a longer dash, which the letters here do not have.
                let more = [airport, runway].into_iter().flatten();
                let heading = more.fold((*name).to_owned(), |all, one| {
                    format!("{all} - {}", one.as_str())
                });
                canvas.text_within(pt(HEADING_X, y), LARGE, HEADING_W, &heading);
            }
            Line::Room => canvas.text(pt(POINT_X, y), LARGE, ROOM),
            Line::Point(point) => leg(canvas, y, point),
        }
        y += PITCH;
    }
    if let Some(active) = shown.active {
        bracket(canvas, shown, active);
    }
    scroll_bar(canvas, shown);
}

/// What the plan is called.
fn name(shown: &PlanList<PLAN_LINES>) -> String {
    let [from, to] = shown.ends.each_ref();
    let [from, to] = [from, to].map(|end| end.as_ref().map_or(ROOM, |end| end.as_str()));
    format!("{from} / {to}")
}

/// A point with the course and the length of its leg.
fn leg(canvas: &mut Canvas<'_>, y: f32, point: &Point) {
    let is_active = point.stands == Stands::Active;
    let [name, value] = if is_active {
        [MAGENTA; 2]
    } else {
        [CYAN, WHITE]
    };
    if let Some(ident) = &point.ident {
        canvas.text(pt(POINT_X, y), LARGE.coloured(name), ident.as_str());
    }
    if point.stands == Stands::First {
        return;
    }
    let course = point
        .course
        .map_or_else(|| NO_COURSE.to_owned(), |course| format!("{course:03}"));
    let style = VALUE.coloured(value);
    canvas.runs(
        pt(COURSE_X, y),
        Align::Right,
        &[(style, &course), (style, "°")],
    );
    let distance = point
        .distance_nm
        .map_or_else(|| NO_DISTANCE.to_owned(), distance);
    let unit = UNIT.coloured(value);
    canvas.runs(
        pt(DISTANCE_X, y),
        Align::Right,
        &[(style, &distance), (unit, "NM")],
    );
}

/// A distance in nautical miles: with tenths below a hundred.
fn distance(nm: f64) -> String {
    // What would be rounded to a hundred has no tenths either.
    if nm < 99.95 {
        format!("{nm:.1}")
    } else {
        format!("{nm:.0}")
    }
}

/// The bracket from the point where the active leg begins to an arrow at the one to which it leads. What of
/// it is above or below the lines shown is cut off.
fn bracket(canvas: &mut Canvas<'_>, shown: &PlanList<PLAN_LINES>, active: ActiveLines) {
    let middle = |line: usize| FIRST + PITCH * (line as f32 - shown.above as f32);
    let [left, width, right] = BRACKET;
    let [head, half] = HEAD;
    let lines = Rect::new(
        FIELD.x,
        FIRST - PITCH / 2.0,
        FIELD.w,
        PITCH * PLAN_LINES as f32,
    );
    canvas.clipped(lines, |canvas| {
        let to = middle(active.to);
        if let Some(from) = active.from.map(middle) {
            canvas.fill(
                Rect::new(left, from - width / 2.0, right - left, width),
                MAGENTA,
            );
            canvas.fill(Rect::new(left, from, width, to - from), MAGENTA);
        }
        canvas.fill(
            Rect::new(left, to - width / 2.0, head - left, width),
            MAGENTA,
        );
        let corners = [pt(head, to - half), pt(right, to), pt(head, to + half)];
        canvas.polygon(&corners, MAGENTA);
    });
}

/// The bar at the right, whose thumb says which part of the list is shown. It is there while there is more.
fn scroll_bar(canvas: &mut Canvas<'_>, shown: &PlanList<PLAN_LINES>) {
    if shown.all <= PLAN_LINES {
        return;
    }
    let [top, foot] = BAR;
    let [wide, least] = THUMB;
    canvas.fill(Rect::new(BAR_X - 0.5, top, 1.0, foot - top), BAR_COLOUR);
    let all = shown.all as f32;
    let high = ((foot - top) * PLAN_LINES as f32 / all).max(least);
    // From the upper to the lower end, as the list goes from its first line to its last.
    let part = shown.above as f32 / (all - PLAN_LINES as f32);
    let thumb = Rect::new(
        BAR_X - wide / 2.0,
        top + (foot - top - high) * part,
        wide,
        high,
    );
    canvas.fill(thumb, BAR_COLOUR);
    for (end, tip) in [(top - 2.0, -3.0), (foot + 2.0, 3.0)] {
        let corners = [
            pt(BAR_X - 2.5, end),
            pt(BAR_X + 2.5, end),
            pt(BAR_X, end + tip),
        ];
        canvas.polygon(&corners, BAR_COLOUR);
    }
}

#[cfg(test)]
mod tests;
