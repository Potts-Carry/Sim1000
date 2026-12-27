// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The box at the top in the middle: the active leg, and the way to its end.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-4-1 and #fig-5-83, which have the original
//! size, to about half a unit.
//!
//! Not here yet: the symbols of turns, holds, arcs and vectors, the messages of the flight plan, and
//! the modes of the autopilot, for which the lower half is empty.

use avionics_base::legs::Side;
use glass_instruments::whole_degrees;
use sim_glass::{Align, Canvas, FaceId, LayerId, Rect, Text, pt};
use sim1000_avionics::flight_plan::{Change, Cue};
use sim1000_avionics::navigation_status::{Leg, NavigationStatus};

use crate::bar::{self, FOOT};
use crate::colours::{AMBER, BAR_LINE, LABEL, MAGENTA};
use crate::screen::SCREEN;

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

/// Draws the box.
pub(super) fn draw(canvas: &mut Canvas<'_>, status: &NavigationStatus) {
    canvas.layer(LayerId::Annunciation);
    bar::ground(canvas, [FIELD.x, FIELD.right()], SCREEN);
    let (left, right) = (pt(FIELD.x, HALF), pt(FIELD.right(), HALF));
    canvas.line(left, right, 1.0, BAR_LINE);
    canvas.line(pt(UPPER, 0.0), pt(UPPER, HALF), 1.0, BAR_LINE);
    for x in LOWER {
        canvas.line(pt(x, HALF), pt(x, FOOT), 1.0, BAR_LINE);
    }
    match (&status.cue, &status.leg) {
        (Some(cue), _) => {
            if !status.is_dark {
                announce(canvas, cue);
            }
        }
        (None, Some(Leg::Direct(to))) => direct(canvas, to),
        (None, Some(Leg::Between(from, to))) => between(canvas, from, to),
        (None, Some(Leg::Selected(degrees, to))) => {
            between(canvas, &format!("obs {degrees:03}\u{b0}"), to);
        }
        (None, None) => {}
    }
    ahead(canvas, status);
}

fn announce(canvas: &mut Canvas<'_>, cue: &Cue) {
    let words = words(cue);
    let (style, [width, _]) = fitting(canvas, [&words, ""], LEG);
    canvas.text(pt(LEG_X - width / 2.0, Y), style, &words);
}

/// What is said of the next turn.
fn words(cue: &Cue) -> String {
    let what = match (cue.change, cue.seconds) {
        (Change::Turn(Side::Left), _) => "Turn left to",
        (Change::Turn(Side::Right), _) => "Turn right to",
        (Change::Track, Some(_)) => "Next DTK",
        (Change::Track, None) => "Next DTK to",
        (Change::Heading, Some(_)) => "Next HDG",
        (Change::Heading, None) => "Next HDG to",
    };
    let when = cue
        .seconds
        .map_or_else(|| "now".to_owned(), |count| format!("in {count} seconds"));
    format!("{what} {:03}\u{b0} {when}", cue.degrees)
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
fn ahead(canvas: &mut Canvas<'_>, status: &NavigationStatus) {
    let colour = if status.dead_reckoning {
        AMBER
    } else {
        MAGENTA
    };
    let figures = FIGURES.coloured(colour);
    let distance = status.ahead.distance_nm.and_then(distance);
    let bearing = status.ahead.bearing;
    let bearing = bearing
        .and_then(|bearing| whole_degrees(bearing.0 as f32))
        .map(|degrees| format!("{degrees:03}"));
    let [left, right] = DISTANCE;
    canvas.text(pt(left, Y + 1.0), NAME.left(), "DIS");
    let runs = [
        (figures, distance.as_deref().unwrap_or("__._")),
        (figures.sized(10.0), "NM"),
    ];
    canvas.runs(pt(right, Y), Align::Right, &runs);
    let [left, right] = BEARING;
    canvas.text(pt(left, Y + 1.0), NAME.left(), "BRG");
    let bearing = format!("{}\u{b0}", bearing.as_deref().unwrap_or("___"));
    canvas.text(pt(right, Y), figures.right(), &bearing);
}

/// The distance as it is read: assumed, PFD-238.
fn distance(nm: f64) -> Option<String> {
    match nm {
        near if (0.0..99.95).contains(&near) => Some(format!("{near:.1}")),
        far if (99.95..9_999.5).contains(&far) => Some(format!("{far:.0}")),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
