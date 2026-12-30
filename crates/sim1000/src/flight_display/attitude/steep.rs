// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What leads back to level flight from a steep pitch: the red chevrons on the pitch scale, and the band
//! of sky or of ground that stays in view when the horizon would leave the screen.
//!
//! Measured in 02177-03b#fig-2-53, in which a pixel is a unit. The two pictures differ from the ones
//! drawn here by up to three units at the corners of the chevrons.

use sim_glass::{Canvas, pt};

use super::super::NOSE;
use super::down;
use crate::colours::CHEVRON;
use crate::screen::SIZE;

/// How much of the other side stays in view at the edge of the screen. The figure shows the sky above;
/// that as much of the ground stays below is assumed.
const BAND: f32 = 99.5;
/// A chevron is drawn while no part of it is farther from the nose than this, in degrees. With the wings
/// level nothing of it is in the window before that, and in a steep bank it does not reach a tape.
const NEAR: f32 = 30.0;
/// Degrees from the mark that is nearer to the horizon to the tip, to where the arms part, and to the end.
const TIP: f32 = 0.6;
const FORK: f32 = 4.0;
const TAIL: f32 = 9.4;

/// Half the width of a chevron at its flat tip, at its end, and of the gap between its arms there.
struct Size {
    tip: f32,
    tail: f32,
    gap: f32,
}

const ABOVE: Size = Size {
    tip: 12.2,
    tail: 38.0,
    gap: 16.5,
};
const BELOW: Size = Size {
    tip: 9.0,
    tail: 31.5,
    gap: 14.5,
};

/// Draws the chevrons round the origin, one between each two long marks from 50 degrees up on and from
/// 30 degrees down on. That they go on to the ends of the scale is assumed.
pub(super) fn chevrons(canvas: &mut Canvas<'_>, pitch: f32) {
    for tens in 5_u8..=8 {
        chevron(canvas, pitch, (f32::from(tens) * 10.0, 1.0), &ABOVE);
    }
    for tens in 3_u8..=8 {
        chevron(canvas, pitch, (f32::from(tens) * -10.0, -1.0), &BELOW);
    }
}

/// The chevron at the mark `from`, which points back to the horizon and widens the other way.
fn chevron(canvas: &mut Canvas<'_>, pitch: f32, (from, away): (f32, f32), size: &Size) {
    if [TIP, TAIL]
        .iter()
        .any(|end| (pitch - from - away * end).abs() > NEAR)
    {
        return;
    }
    // What is farther from the nose is seen larger, as the marks are.
    let at = |half: f32, degrees: f32| {
        let angle = pitch - from - away * degrees;
        (half / angle.to_radians().cos(), down(angle))
    };
    let corners = [
        at(-0.5, TIP),
        at(size.tip, TIP),
        at(size.tail, TAIL),
        at(size.gap, TAIL),
        at(-0.5, FORK),
    ];
    // Two arms, each without a corner that goes inwards. They overlap a little in the middle.
    for side in [-1.0, 1.0] {
        canvas.polygon(&corners.map(|(x, y)| pt(side * x, y)), CHEVRON);
    }
}

/// Where the horizon is held when it is farther than that from the nose, in a picture that is `turned`:
/// its distance below the nose, or above it when `line` is less than nothing.
pub(in crate::flight_display) fn held(line: f32, turned: f32) -> Option<f32> {
    let limit = edge(line, turned) - BAND;
    (line.abs() > limit).then_some(limit * line.signum())
}

/// How far it is from the nose to the edge of the screen on the side of the horizon.
fn edge(line: f32, turned: f32) -> f32 {
    let (sin, cos) = turned.sin_cos();
    let (right, below) = (-line.signum() * sin, line.signum() * cos);
    let [wide, high] = SIZE.map(|size| size as f32);
    let across = if right > 0.0 { wide - NOSE.x } else { NOSE.x };
    let along = if below > 0.0 { high - NOSE.y } else { NOSE.y };
    // In a direction that never comes to one of the edges the other is met first.
    (across / right.abs()).min(along / below.abs())
}

#[cfg(test)]
mod tests;
