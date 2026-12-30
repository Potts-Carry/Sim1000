// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The sign of the aircraft on a map.

use sim_glass::{Canvas, FaceId, Point, Rgba8, Text, pt};
use sim1000_avionics::map::Map;

use super::view::View;
use crate::colours::{AMBER, BLACK, WHITE};

/// The sign on a map is so much smaller than that in the compass.
const SMALL: f32 = 0.85;
/// Round it, so that it is seen over any ground.
const EDGE: f32 = 2.0;
/// Without a known direction of the nose a disc stands there: its radius, that of its dark middle, and the rings
/// between them. As in 02177-03b#tab-5-7.
const DISC: [f32; 4] = [18.5, 15.5, 12.5, 3.0];
const RINGS: [Rgba8; 4] = [
    Rgba8::rgb(60, 64, 68),
    Rgba8::rgb(190, 194, 198),
    Rgba8::rgb(140, 145, 150),
    BLACK,
];
/// Over it while its place is only reckoned.
const RECKONED: Text = Text::new(FaceId::Bold, 13.0, AMBER);

/// The corners of its body, its wings and its tail, `size` times as large as in the compass, with its middle `at`
/// and turned clockwise.
pub(crate) fn corners(at: Point, turned_rad: f32, size: f32) -> [Vec<Point>; 3] {
    const BODY: [(f32, f32); 3] = [(1.0, -19.5), (3.4, -15.0), (3.4, 14.0)];
    const WINGS: [(f32, f32); 4] = [(3.4, -6.0), (18.0, -1.0), (18.0, 2.0), (3.4, 2.4)];
    const TAIL: [(f32, f32); 3] = [(3.4, 12.5), (8.0, 16.0), (8.0, 18.5)];
    let (sin, cos) = turned_rad.sin_cos();
    [&BODY[..], &WINGS, &TAIL].map(|half| {
        // The right half from the front to the back, and the left one back again.
        let right = half.iter().map(|(x, y)| (*x, *y));
        let left = half.iter().rev().map(|(x, y)| (-x, *y));
        let all = right.chain(left).map(|(x, y)| (x * size, y * size));
        all.map(|(x, y)| pt(at.x + x * cos - y * sin, at.y + x * sin + y * cos))
            .collect()
    })
}

/// Draws it as far as it is known how it flies: in the `middle` of a map that is about it and has not been moved, and
/// otherwise where it is, if that is known.
pub(super) fn draw(canvas: &mut Canvas<'_>, middle: Point, view: &View, map: &Map) {
    let elsewhere = map.subject.middle().or(map.pointer.map(|its| its.middle));
    let at = match elsewhere {
        None => Some(middle),
        Some(_) => map.at.either().and_then(|at| view.of(at)),
    };
    let Some(at) = at else {
        return;
    };
    if let Some(nose) = map.nose_deg {
        let parts = corners(at, view.turned(nose), SMALL);
        for part in &parts {
            canvas.outline(part, EDGE, BLACK);
        }
        for part in &parts {
            canvas.polygon(part, WHITE);
        }
    } else {
        for (radius, colour) in DISC.into_iter().zip(RINGS) {
            canvas.disc(at, radius, colour);
        }
    }
    if map.at.is_reckoned() {
        canvas.edged_text(at, RECKONED, BLACK, "DR");
    }
}
