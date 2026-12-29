// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The command bars: the attitude that the director asks for, against the symbol of the aircraft.
//!
//! Their shape is derived: measured in 02177-03b#fig-7-4, and compared with #fig-7-2, to about half a unit.

use avionics_afcs::demand::Commands;
use sim_glass::{Canvas, pt};

use super::super::attitude::down;
use crate::colours::{BLACK, MAGENTA};
use crate::flight_display::NOSE;

/// Assumed: how far up and down their point goes, so that the whole of them stays on the scale of the pitch in
/// level flight. One that is asked for more sees them at the edge.
const HELD: [f32; 2] = [-135.0, 75.0];
/// The width of their edges.
const EDGE: f32 = 1.5;

/// Draws them where `commands` puts them in an aircraft that has this `pitch` and `bank`. They lie as the
/// symbol does when the aircraft does what they ask for.
pub(in crate::flight_display) fn draw(
    canvas: &mut Canvas<'_>,
    commands: Commands,
    [pitch, bank]: [f32; 2],
) {
    let [highest, lowest] = HELD;
    let there = down(pitch - commands.pitch_deg as f32).clamp(highest, lowest);
    let turned = (commands.roll_deg as f32 - bank).to_radians();
    canvas.placed(pt(NOSE.x, NOSE.y + there), turned, |canvas| {
        for side in [-1.0, 1.0] {
            let at = |x: f32, y: f32| pt(side * x, y);
            let (shoulder, inner) = (at(142.0, 18.0), at(122.5, 29.5));
            let long = [at(0.0, 0.0), shoulder, inner];
            let end = [shoulder, at(142.0, 29.5), inner];
            for part in [long, end] {
                canvas.edged_polygon(&part, MAGENTA, EDGE, BLACK);
            }
        }
    });
}

#[cfg(test)]
mod tests;
