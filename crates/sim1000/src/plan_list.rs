// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The lines of a flight plan, which both displays draw alike and each in its own places.

use sim_glass::{Align, Canvas, Rect, Rgba8, Text, pt};
use sim1000_avionics::altitude_entry::AltitudeEntry;
use sim1000_avionics::leg_name::LegEnd;
use sim1000_avionics::plan_list::{ActiveLines, CursorOn, Line, PlanList, Point, Stands};
use sim1000_avionics::setup::North;
use sim1000_avionics::stored_plans::PlanName;

use crate::colours::{BLACK, CYAN, MAGENTA, WHITE};
use crate::entry::{self, LIT};
use crate::scroll_bar::{self, Bar};
use crate::{direction, placed, procedure_loading, procedure_name};

/// Where a point can be entered, and what stands for a value that nobody knows or needs.
pub(crate) const ROOM: &str = "______";
/// What a heading has for an airport and for a runway that is not chosen: 02177-03b#fig-5-69.
const NO_AIRPORT: &str = "____";
const NO_RUNWAY: &str = "RW__";
const NO_COURSE: &str = "___";
const NO_DISTANCE: &str = "____";

/// How far the triangle of a new point begins before the names, and how much of a line it is above the middle.
/// Measured in 02177-03b#fig-5-42, which shows the page; that it is so in the window too is assumed.
const INSERTION: [f32; 2] = [8.4, 0.39];
/// How much of a line is under the cursor on the line of a procedure, and how far before the letters it begins.
/// Measured in 02177-03b#fig-5-71.
const PROCEDURE_LIT: [f32; 2] = [0.7, 1.5];

/// Where a display has what belongs to its list, and how large.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Places {
    /// The left end of the name of the plan, and its middle.
    pub(crate) name: [f32; 2],
    /// The middle of the first line, and from one to the next.
    pub(crate) first: f32,
    pub(crate) pitch: f32,
    /// Where a heading begins, how far it goes at most, and where a point begins.
    pub(crate) heading: [f32; 2],
    pub(crate) point: f32,
    /// The right edges of the course and of the distance, and of the altitude where there is one.
    pub(crate) course: f32,
    pub(crate) distance: f32,
    pub(crate) altitude: Option<f32>,
    /// The bracket of the active leg: its left edge, how wide it is, and where it ends at the right.
    pub(crate) bracket: [f32; 3],
    /// The head of its arrow: where it begins, and half its height.
    pub(crate) head: [f32; 2],
    /// The scroll bar.
    pub(crate) bar: Bar,
    /// The letters of the names, of the values and of their units.
    pub(crate) names: Text,
    pub(crate) values: Text,
    pub(crate) units: Text,
}

/// Draws the name of the plan, its lines, the bracket of the active leg and the scroll bar.
pub(crate) fn draw<const LINES: usize>(
    canvas: &mut Canvas<'_>,
    places: &Places,
    shown: &PlanList<LINES>,
    north: North,
) {
    let [x, y] = places.name;
    let wide = places.bar.x - x;
    title(
        canvas,
        Rect::new(x, y - LIT / 2.0, wide, LIT),
        places.names,
        shown,
    );
    let cursor = shown.cursor;
    for (number, line) in shown.lines.iter().flatten().enumerate() {
        let y = places.first + places.pitch * number as f32;
        let its = cursor.filter(|cursor| cursor.line == shown.above + number);
        let on_altitude = its.and_then(|cursor| match cursor.on {
            CursorOn::Name => None,
            CursorOn::Altitude(entry) => Some((entry, cursor.is_dark)),
        });
        let on_name = its.filter(|_| on_altitude.is_none());
        if on_name.is_some() {
            let is_procedure = matches!(line, Line::Procedure(_));
            let left = if is_procedure {
                places.heading[0]
            } else {
                places.point
            };
            insertion(canvas, left, y - places.pitch * INSERTION[1]);
        }
        let is_lit = on_name.is_some_and(|cursor| !cursor.is_dark);
        match line {
            Line::Heading {
                name,
                airport,
                runway,
            } => {
                // The original has a longer dash, which the letters here do not have.
                let airport = airport.as_ref().map_or(NO_AIRPORT, |ident| ident.as_str());
                let runway = runway.as_ref().map_or(NO_RUNWAY, |ident| ident.as_str());
                let [x, width] = places.heading;
                let heading = format!("{name} - {airport} - {runway}");
                canvas.text_within(pt(x, y), places.names, width, &heading);
            }
            Line::Enroute => {
                let [x, width] = places.heading;
                canvas.text_within(pt(x, y), places.names, width, "Enroute");
            }
            Line::Procedure(kind) => {
                if let Some(procedure) = shown.procedure(*kind) {
                    let [x, width] = places.heading;
                    if is_lit {
                        let [high, before] = [places.pitch * PROCEDURE_LIT[0], PROCEDURE_LIT[1]];
                        canvas.fill(Rect::new(x - before, y - high / 2.0, width, high), CYAN);
                    }
                    let colour = if is_lit { BLACK } else { CYAN };
                    let letters = (places.names.coloured(colour), places.units.coloured(colour));
                    procedure_name::heading(procedure).draw(canvas, pt(x, y), letters, width);
                }
            }
            Line::Room => {
                line_name(canvas, places, y, [ROOM, ""], (CYAN, is_lit));
            }
            Line::Point(point) => {
                leg(canvas, places, y, point, (is_lit, north));
                altitude(canvas, places, y, point, on_altitude);
            }
        }
    }
    if let Some(active) = shown.active {
        bracket(canvas, places, [shown.above, LINES], active);
    }
    scroll_bar::draw(canvas, &places.bar, [shown.above, LINES, shown.all]);
}

/// The name of the plan. Under the cursor it is dark on cyan, and of a comment that is being written one letter is;
/// that this looks as the entry of a name does is assumed.
fn title<const LINES: usize>(
    canvas: &mut Canvas<'_>,
    room: Rect,
    style: Text,
    shown: &PlanList<LINES>,
) {
    let y = room.centre().y;
    let is_lit = shown.on_name.is_some_and(|cursor| !cursor.is_dark);
    if let Some(entry) = shown.on_name.and_then(|cursor| cursor.entry) {
        let letters = entry.written();
        if is_lit {
            entry::draw_words(canvas, room, style, letters, entry.place.saturating_add(1));
        } else {
            canvas.text(pt(room.x, y), style, letters);
        }
        return;
    }
    let name = written(&shown.name);
    if is_lit {
        let wide = canvas.width(style, &name).min(room.w) + 4.0;
        canvas.fill(Rect::new(room.x - 2.0, room.y, wide, room.h), CYAN);
    }
    let style = if is_lit { style.coloured(BLACK) } else { style };
    canvas.text_within(pt(room.x, y), style, room.w, &name);
}

/// What a plan is called: as the crew has written, and otherwise by its ends. For what is not there are lines.
pub(crate) fn written(plan: &PlanName) -> String {
    if !plan.comment.is_empty() {
        return plan.comment.as_str().to_owned();
    }
    let ends = plan.ends.each_ref();
    let [from, to] = ends.map(|end| end.as_ref().map_or(ROOM, |end| end.as_str()));
    format!("{from} / {to}")
}

/// The small triangle that says where a new point goes: before what begins at `left`, above the line of the cursor.
fn insertion(canvas: &mut Canvas<'_>, left: f32, y: f32) {
    let x = left - INSERTION[0];
    let corners = [pt(x, y - 4.5), pt(x + 4.0, y), pt(x, y + 4.5)];
    canvas.polygon(&corners, CYAN);
}

/// The name at the left of a line with its unit, and where it ends. Under the cursor it is dark, and its colour is that
/// of the ground.
fn line_name(
    canvas: &mut Canvas<'_>,
    places: &Places,
    y: f32,
    [name, unit]: [&str; 2],
    (colour, is_lit): (Rgba8, bool),
) -> f32 {
    let wide = canvas.width(places.names, name) + canvas.width(places.units, unit);
    if is_lit {
        let ground = Rect::new(places.point - 2.0, y - LIT / 2.0, wide + 4.0, LIT);
        canvas.fill(ground, colour);
    }
    let colour = if is_lit { BLACK } else { colour };
    let [names, units] = [places.names, places.units].map(|letters| letters.coloured(colour));
    let at = pt(places.point, y);
    canvas.runs(at, Align::Left, &[(names, name), (units, unit)]);
    places.point + wide
}

/// A point with the course and the length of its leg.
fn leg(
    canvas: &mut Canvas<'_>,
    places: &Places,
    y: f32,
    point: &Point,
    (is_lit, north): (bool, North),
) {
    let is_active = point.stands == Stands::Active;
    let [name, value] = if is_active {
        [MAGENTA; 2]
    } else {
        [CYAN, WHITE]
    };
    if point.name.end != LegEnd::Nameless {
        let (word, unit, role) = procedure_loading::leg(&point.name);
        let behind = line_name(canvas, places, y, [&word, unit], (name, is_lit));
        let role_style = places.names.left().coloured(value);
        canvas.text(pt(behind, y), role_style, role);
    }
    if point.stands == Stands::First {
        return;
    }
    let course = point
        .course
        .map_or_else(|| NO_COURSE.to_owned(), |course| format!("{course:03}"));
    let (style, unit) = (places.values.coloured(value), places.units.coloured(value));
    canvas.runs(
        pt(places.course, y),
        Align::Right,
        &[
            (style, if point.name.is_heading { "hdg " } else { "" }),
            (style, &course),
            (style, "°"),
            (unit, direction::letter(north)),
        ],
    );
    let (distance, value) = point.distance_nm.map_or_else(
        || (NO_DISTANCE.to_owned(), value),
        |nm| placed::coloured(nm.map(distance), value),
    );
    let (style, unit) = (style.coloured(value), places.units.coloured(value));
    canvas.runs(
        pt(places.distance, y),
        Align::Right,
        &[(style, &distance), (unit, "NM")],
    );
}

/// The altitude of a point, where the list has a column for that, or what is being entered there.
fn altitude(
    canvas: &mut Canvas<'_>,
    places: &Places,
    y: f32,
    point: &Point,
    cursor: Option<(Option<AltitudeEntry>, bool)>,
) {
    let Some(right) = places.altitude.filter(|_| point.stands != Stands::First) else {
        return;
    };
    let (end, letters) = (pt(right, y), [places.values, places.units]);
    match cursor {
        Some((Some(entry), is_dark)) => altitude::entered(canvas, end, letters, &entry, is_dark),
        cursor => {
            let is_lit = cursor.is_some_and(|(_, is_dark)| !is_dark);
            altitude::draw(canvas, end, letters, point.altitude, is_lit);
        }
    }
}

/// A distance in nautical miles: with tenths below a hundred.
pub(crate) fn distance(nm: f64) -> String {
    // What would be rounded to a hundred has no tenths either.
    if nm < 99.95 {
        format!("{nm:.1}")
    } else {
        format!("{nm:.0}")
    }
}

/// The bracket from the point where the active leg begins to an arrow at the one to which it leads. What of
/// it is above or below the lines shown is cut off.
fn bracket(
    canvas: &mut Canvas<'_>,
    places: &Places,
    [above, lines]: [usize; 2],
    active: ActiveLines,
) {
    let (first, pitch) = (places.first, places.pitch);
    let middle = |line: usize| first + pitch * (line as f32 - above as f32);
    let [left, width, right] = places.bracket;
    let [head, half] = places.head;
    let lines = Rect::new(
        left,
        first - pitch / 2.0,
        right - left,
        pitch * lines as f32,
    );
    canvas.clipped(lines, |canvas| {
        let to = middle(active.to);
        if let Some(from) = active.from.map(middle) {
            canvas.fill(
                Rect::new(left, from - width / 2.0, right - left, width),
                MAGENTA,
            );
            canvas.fill(
                Rect::new(left, from.min(to), width, (to - from).abs()),
                MAGENTA,
            );
        }
        canvas.fill(
            Rect::new(left, to - width / 2.0, head - left, width),
            MAGENTA,
        );
        let corners = [pt(head, to - half), pt(right, to), pt(head, to + half)];
        canvas.polygon(&corners, MAGENTA);
    });
}

pub(crate) mod altitude;
#[cfg(test)]
mod tests;
