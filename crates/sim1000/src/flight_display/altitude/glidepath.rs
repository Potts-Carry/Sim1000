// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The path down of an approach by satellite on the scale at the left of the tape.
//!
//! Sizes are derived: measured in 02177-03b#fig-2-12 and #fig-2-14, which have the original size, to about half a
//! unit.

use sim_glass::{Canvas, Point, Rect, Rgba8, pt};
use sim1000_avionics::flight_plan::{Glidepath, Lies};

use super::glideslope::{self, GROUND, MIDDLE};
use crate::colours::{AMBER, BLACK, FIGURES, MAGENTA, WHITE};

/// Half the diamond, across and along, without its dark edge; and half the line of the hollow one.
const DIAMOND: [f32; 2] = [7.5, 9.4];
const HOLLOW: [f32; 2] = [7.8, 9.4];
/// The pentagon of the path by the altimeter, which points to the left: its point, where it becomes narrower and its
/// right side, from the middle of the scale, and half its height.
const PENTAGON: [f32; 3] = [-7.3, -1.1, 7.7];
const PENTAGON_HALF: f32 = 9.7;
/// The lines beside which the aircraft is too far off the path: how far from the left side of the scale, and how wide.
const LIMITS: [f32; 2] = [1.0, 3.0];

/// Draws the path and its scale. That is there already where it `has_scale` for the way down of the plan.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: Glidepath, has_scale: bool) {
    match shown {
        Glidepath::Preview(lies) => {
            if !has_scale {
                glideslope::scale(canvas, "G", FIGURES);
            }
            canvas.outline(&corners(&lies, HOLLOW), 2.0, FIGURES);
        }
        Glidepath::Guides(lies) => {
            let letter = if lies.is_by_air { "V" } else { "G" };
            glideslope::scale(canvas, letter, MAGENTA);
            limits(canvas, &lies);
            let colour = if lies.is_beyond_limits() {
                AMBER
            } else {
                MAGENTA
            };
            if lies.is_by_air {
                solid(canvas, &pentagon(&lies), colour);
            } else {
                solid(canvas, &corners(&lies, DIAMOND), colour);
            }
        }
        Glidepath::Missing => {
            glideslope::scale(canvas, "G", MAGENTA);
            glideslope::missing(canvas, "GP");
        }
    }
}

/// Draws a shape with its dark edge.
fn solid(canvas: &mut Canvas<'_>, corners: &[Point], colour: Rgba8) {
    canvas.outline(corners, 2.0, BLACK);
    canvas.polygon(corners, colour);
}

fn pentagon(lies: &Lies) -> [Point; 5] {
    let y = glideslope::height(lies.above);
    let [point, narrows, right] = PENTAGON.map(|x| MIDDLE.x + x);
    let (upper, lower) = (y - PENTAGON_HALF, y + PENTAGON_HALF);
    [
        pt(point, y),
        pt(narrows, upper),
        pt(right, upper),
        pt(right, lower),
        pt(narrows, lower),
    ]
}

fn corners(lies: &Lies, [half, long]: [f32; 2]) -> [Point; 4] {
    let y = glideslope::height(lies.above);
    [
        pt(MIDDLE.x, y - long),
        pt(MIDDLE.x + half, y),
        pt(MIDDLE.x, y + long),
        pt(MIDDLE.x - half, y),
    ]
}

/// Draws the lines from where the aircraft is too far off the path to both ends of the scale.
fn limits(canvas: &mut Canvas<'_>, lies: &Lies) {
    let Some(from) = lies.limits else { return };
    let colour = if lies.is_beyond_limits() {
        AMBER
    } else {
        WHITE
    };
    let [side, wide] = LIMITS;
    let [upper, lower] = [from, -from].map(glideslope::height);
    for (top, bottom) in [(GROUND.y, upper), (lower, GROUND.bottom())] {
        let line = Rect::new(GROUND.x + side, top, wide, bottom - top);
        canvas.fill(line, colour);
    }
}

#[cfg(test)]
mod tests;
