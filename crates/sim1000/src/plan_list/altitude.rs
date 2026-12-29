// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The altitude at the right of a point in the list of a flight plan.
//!
//! What it looks like is that of 02177-03b#tab-5-11 and #fig-5-55. Places are measured there, scaled as the page is, to
//! about half a unit. That the line above an altitude is as far away as the one below it is assumed.

use avionics_base::navdata::AltitudeLimit;
use sim_glass::{Align, Canvas, Point, Rect, Rgba8, Text, pt};
use sim1000_avionics::vertical_navigation::PointAltitude;

use crate::colours::{CYAN, PENCIL, PENCIL_RING, WHITE};

/// What stands for an altitude that is not there.
const ROOM: &str = "_____";

/// A line above or below the letters: how far from their middle, how thick it is, and how far it goes beyond their end.
const LIMIT: [f32; 3] = [12.3, 1.5, 1.7];
/// The two lines through an altitude that cannot be flown: how far their ends are from the middle, and how wide they are.
const BARRED: [f32; 2] = [9.9, 1.0];
/// The pencil: its tip and its other end from the right end of the letters at their middle, and how wide it is.
const PENCIL_FROM: [f32; 2] = [5.0, 12.4];
const PENCIL_TO: [f32; 2] = [22.6, -5.0];
const PENCIL_WIDTH: f32 = 4.6;
/// Its parts from the tip: each as far as this share of its length, how wide by the whole, and its colour. The dark
/// one is the ring before its other end.
const PARTS: [(f32, f32, Rgba8); 4] = [
    (0.16, 0.5, WHITE),
    (0.80, 1.0, PENCIL),
    (0.86, 1.0, PENCIL_RING),
    (1.0, 1.0, PENCIL),
];

/// Draws it with its right end at `end`, in letters for the figures and for the unit.
pub(super) fn draw(
    canvas: &mut Canvas<'_>,
    end: Point,
    letters: [Text; 2],
    altitude: PointAltitude,
) {
    let (figures, colour) = match altitude {
        PointAltitude::Blank => return,
        PointAltitude::Room { is_open } => (ROOM.to_owned(), if is_open { CYAN } else { WHITE }),
        PointAltitude::Counts { ft, .. } => (format!("{ft:.0}"), CYAN),
        PointAltitude::Published(limit) => (format!("{:.0}", lowest(limit)), WHITE),
        PointAltitude::Expected(ft) => (format!("{:.0}", (ft / 10.0).round() * 10.0), WHITE),
    };
    let [figure, unit] = letters.map(|text| text.coloured(colour));
    canvas.runs(end, Align::Right, &[(figure, &figures), (unit, "FT")]);
    let wide = canvas.width(figure, &figures) + canvas.width(unit, "FT");
    match altitude {
        PointAltitude::Published(limit) => {
            let (above, below) = match limit {
                AltitudeLimit::At(_) => (true, true),
                // Of two altitudes the lower one is told.
                AltitudeLimit::AtOrAbove(_) | AltitudeLimit::Between(..) => (false, true),
                AltitudeLimit::AtOrBelow(_) => (true, false),
            };
            let [away, thick, beyond] = LIMIT;
            for (is_there, y) in [(above, end.y - away), (below, end.y + away)] {
                if is_there {
                    let line = Rect::new(end.x - wide, y - thick / 2.0, wide + beyond, thick);
                    canvas.fill(line, WHITE);
                }
            }
        }
        PointAltitude::Counts {
            is_own, is_barred, ..
        } => {
            if is_barred {
                barred(canvas, end, wide);
            }
            if is_own {
                pencil(canvas, end);
            }
        }
        _ => {}
    }
}

/// The altitude of a limit that is told: feet.
const fn lowest(limit: AltitudeLimit) -> f64 {
    match limit {
        AltitudeLimit::At(ft)
        | AltitudeLimit::AtOrAbove(ft)
        | AltitudeLimit::AtOrBelow(ft)
        | AltitudeLimit::Between(ft, _) => ft,
    }
}

/// Draws two lines from corner to corner of letters that are so wide.
fn barred(canvas: &mut Canvas<'_>, end: Point, wide: f32) {
    let [away, width] = BARRED;
    let left = end.x - wide;
    for up in [away, -away] {
        canvas.line(
            pt(left, end.y - up),
            pt(end.x + LIMIT[2], end.y + up),
            width,
            CYAN,
        );
    }
}

/// Draws the pencil that says that the crew has given the altitude.
fn pencil(canvas: &mut Canvas<'_>, end: Point) {
    let [from, to] = [PENCIL_FROM, PENCIL_TO];
    let at = |share: f32| {
        pt(
            end.x + from[0] + (to[0] - from[0]) * share,
            end.y + from[1] + (to[1] - from[1]) * share,
        )
    };
    let mut behind = 0.0;
    for (share, width, colour) in PARTS {
        canvas.line(at(behind), at(share), PENCIL_WIDTH * width, colour);
        behind = share;
    }
}
