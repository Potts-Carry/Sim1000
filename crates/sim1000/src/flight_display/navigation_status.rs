// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The box at the top in the middle: the active leg, and the way to its end.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-4-1 and #fig-5-83, which have the original
//! size, to about half a unit.
//!
//! Not here yet: the symbols of turns, holds, arcs and vectors. The lower half has the modes of the autopilot.

use avionics_base::legs::Side;
use glass_instruments::whole_degrees;
use sim_glass::{Align, Canvas, FaceId, LayerId, Rect, Text, pt};
use sim1000_avionics::arrival::Arrival;
use sim1000_avionics::autopilot::Autopilot;
use sim1000_avionics::navigation_status::{Leg, NavigationStatus};
use sim1000_avionics::setup::North;
use sim1000_avionics::turn_ahead::{Announced, Follows};

use super::autopilot;
use crate::bar::{self, FOOT};
use crate::colours::{BAR_LINE, BAR_UPRIGHT, BLACK, LABEL, MAGENTA, WHITE};
use crate::screen::SCREEN;
use crate::{direction, placed};

/// The whole box.
pub(super) const FIELD: Rect = Rect::new(258.6, 0.0, 507.1, FOOT);
/// The line between the halves, and those that divide them.
const HALF: f32 = 26.0;
const UPPER: f32 = 540.2;
const LOWER: [f32; 2] = [381.0, 497.0];
/// The middle of the letters, and that of the leg.
const Y: f32 = 14.2;
const LEG_X: f32 = 399.0;
/// The room for the leg.
const LEG: f32 = 270.0;
/// The length of the arrow of a leg, and the room at each side of it.
const ARROW: f32 = 24.7;
const GAP: f32 = 8.0;
/// Where the names of the figures begin, and where the figures end.
const DISTANCE: [f32; 2] = [542.7, 641.3];
const BEARING: [f32; 2] = [668.7, 750.5];

const NAME: Text = Text::new(FaceId::Regular, 12.2, LABEL);
const FIGURES: Text = Text::new(FaceId::Regular, 14.0, MAGENTA);
const WAYPOINT: Text = Text::new(FaceId::Regular, 14.0, MAGENTA);
/// That the descent begins soon, in the place of distance and bearing: 02177-03b#fig-7-15.
const DESCENT: Rect = Rect::new(547.6, 3.0, 210.0, 20.0);
const DESCENT_WORDS: Text = Text::new(FaceId::Regular, 11.6, BLACK);
/// Its colour is assumed: requirement FPL-229.
const ANNUNCIATION: Text = WAYPOINT.coloured(WHITE);

/// Draws the box.
pub(super) fn draw(
    canvas: &mut Canvas<'_>,
    status: &NavigationStatus,
    north: North,
    shown: &Autopilot,
) {
    canvas.layer(LayerId::Annunciation);
    bar::ground(canvas, [FIELD.x, FIELD.right()], SCREEN);
    let (left, right) = (pt(FIELD.x, HALF), pt(FIELD.right(), HALF));
    canvas.line(left, right, 1.0, BAR_LINE);
    canvas.line(pt(UPPER, 0.0), pt(UPPER, HALF), 1.0, BAR_UPRIGHT);
    for x in LOWER {
        canvas.line(pt(x, HALF), pt(x, FOOT), 1.0, BAR_UPRIGHT);
    }
    autopilot::modes(canvas, shown);
    if let Some(next) = status.announced {
        if !next.is_dark {
            let words = announced(next, north);
            canvas.text_within(pt(LEG_X, Y), ANNUNCIATION, LEG, &words);
        }
        return ahead(canvas, status, north);
    }
    if let Some(arrival) = status.arrival {
        let words = match arrival {
            Arrival::Reached => "Arrival at waypoint",
            Arrival::Near => "Arriving at waypoint",
        };
        canvas.text(pt(LEG_X, Y), ANNUNCIATION, words);
        return ahead(canvas, status, north);
    }
    match &status.leg {
        Some(Leg::Direct(to)) => direct(canvas, to),
        Some(Leg::Between(from, to)) => between(canvas, from, to),
        Some(Leg::Selected(degrees, to)) => {
            let course = direction::figures(Some(*degrees));
            let course = format!("obs {course}{}", direction::letter(north));
            between(canvas, &course, to);
        }
        None => {}
    }
    ahead(canvas, status, north);
}

/// What follows the active leg, in the words of 02177-03b#when-does-turn-anticipation-begin.
fn announced(next: Announced, north: North) -> String {
    let (what, now) = match next.follows {
        Follows::Turn(Side::Left) => ("Turn left to", "Turn left to"),
        Follows::Turn(Side::Right) => ("Turn right to", "Turn right to"),
        Follows::Course => ("Next DTK", "Next DTK to"),
        Follows::Heading => ("Next HDG", "Next HDG to"),
    };
    let onto = direction::figures(Some(next.degrees));
    let letter = direction::letter(north);
    next.seconds.map_or_else(
        || format!("{now} {onto}{letter} now"),
        |seconds| format!("{what} {onto}{letter} in {seconds} seconds"),
    )
}

/// The letters of the leg, small enough for `room`.
fn fitting(canvas: &mut Canvas<'_>, names: [&str; 2], room: f32) -> (Text, [f32; 2]) {
    let widths = names.map(|name| canvas.width(WAYPOINT, name));
    let whole: f32 = widths.iter().sum();
    let part = if whole > room { room / whole } else { 1.0 };
    let style = WAYPOINT.sized(WAYPOINT.size * part).left();
    (style, widths.map(|width| width * part))
}

fn between(canvas: &mut Canvas<'_>, from: &str, to: &str) {
    let symbol = ARROW + 2.0 * GAP;
    let (style, [before, after]) = fitting(canvas, [from, to], LEG - symbol);
    let left = LEG_X - (before + symbol + after) / 2.0;
    canvas.text(pt(left, Y), style, from);
    bar::arrow(canvas, pt(left + before + GAP, Y), ARROW, MAGENTA);
    canvas.text(pt(left + before + symbol, Y), style, to);
}

fn direct(canvas: &mut Canvas<'_>, to: &str) {
    let symbol = ARROW + GAP;
    let (style, [_, width]) = fitting(canvas, ["", to], LEG - symbol);
    let left = LEG_X - (symbol + width) / 2.0;
    canvas.text(pt(left + ARROW / 2.0 - 1.0, Y), WAYPOINT, "D");
    bar::arrow(canvas, pt(left, Y), ARROW, MAGENTA);
    canvas.text(pt(left + symbol, Y), style, to);
}

/// Distance and bearing. In the place of a figure that is not known there are lines.
fn ahead(canvas: &mut Canvas<'_>, status: &NavigationStatus, north: North) {
    if status.begins_descent {
        canvas.fill(DESCENT, WHITE);
        canvas.text(DESCENT.centre(), DESCENT_WORDS, "TOD within 1 minute");
        return;
    }
    let (ahead, colour) = placed::coloured(status.ahead, MAGENTA);
    let figures = FIGURES.coloured(colour);
    let distance = ahead.distance_nm.and_then(distance);
    let bearing = ahead.bearing;
    let bearing = bearing.and_then(|bearing| whole_degrees(bearing.0 as f32));
    let [left, right] = DISTANCE;
    canvas.text(pt(left, Y + 1.0), NAME.left(), "DIS");
    let runs = [
        (figures, distance.as_deref().unwrap_or("__._")),
        (figures.sized(10.0), "NM"),
    ];
    canvas.runs(pt(right, Y), Align::Right, &runs);
    let [left, right] = BEARING;
    canvas.text(pt(left, Y + 1.0), NAME.left(), "BRG");
    let runs = [
        (figures, &*direction::figures(bearing)),
        (figures.sized(10.0), direction::letter(north)),
    ];
    canvas.runs(pt(right, Y), Align::Right, &runs);
}

/// The distance as it is read: assumed, PFD-238.
pub(crate) fn distance(nm: f64) -> Option<String> {
    match nm {
        near if (0.0..99.95).contains(&near) => Some(format!("{near:.1}")),
        far if (99.95..9_999.5).contains(&far) => Some(format!("{far:.0}")),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
