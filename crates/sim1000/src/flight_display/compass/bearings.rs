// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The two bearing pointers on the compass, the ring that keeps them away from the bar of the deviation, and
//! their windows below the compass at its left and at its right.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-2-21, which has the original size, to
//! about half a unit.

use sim_glass::{Align, Canvas, FaceId, Rgba8, Text, pt};
use sim1000_avionics::bearings::{Name, Pointer};
use sim1000_avionics::navigation_source::Source;
use sim1000_avionics::radios::Which;

use super::form::{Form, RADIUS};
use crate::colours::{BEARING, CYAN, FIGURES, MAGENTA, WHITE};
use crate::flight_display::navigation_status::distance;
use crate::placed;

/// How wide the lines of the pointers are.
const WIDTH: f32 = 1.7;
/// The ring.
const RING: f32 = 81.0;
/// Along a pointer from the middle: its tip, where its two wings meet, their ends, and the end of its tail;
/// and how far the ends of the wings are to the side.
const TIP: f32 = 114.5;
const MEET: f32 = 106.3;
const WINGS: f32 = 93.7;
const TAIL: f32 = 118.5;
const ASIDE: f32 = 14.7;
/// The double pointer: half of what is between its lines, and where they are joined at the tail.
const APART: f32 = 5.0;
const JOINED: f32 = 111.5;

/// The lower line of each window: the middle of the letters, and of the small ones, which stand on the same
/// line; the edge of the sign that is nearer to the compass, how long the sign is, and what lies between the
/// words.
const LINE: f32 = 725.8;
const SMALL_LINE: f32 = 727.2;
const EDGES: [f32; 2] = [422.0, 500.0];
const SIGN: f32 = 18.0;
const SPACE: f32 = 5.5;
/// The upper line: its middle, and where the distance ends that is nearer to the compass.
const UPPER: f32 = 700.3;
const DISTANCES: [f32; 2] = [348.5, 572.5];
const SOURCE: Text = Text::new(FaceId::Regular, 11.8, CYAN);
const NAME: Text = Text::new(FaceId::Regular, 14.7, WHITE);

/// Draws the ring and the pointers, for a card whose upper end is at `heading`. The ring is there with either
/// window. Basis: assumed. The card with a map has none: requirement PFD-105. That the pointers are as far from its
/// rim as from that of the whole card is assumed.
pub(super) fn pointers(
    canvas: &mut Canvas<'_>,
    shown: &[Option<Pointer>; 2],
    form: &Form,
    heading: f32,
) {
    if shown.iter().all(Option::is_none) {
        return;
    }
    for (one, is_double) in shown.iter().zip([false, true]) {
        let Some(to) = one.and_then(|one| one.to) else {
            continue;
        };
        let (to, colour) = placed::coloured(to, BEARING);
        let angle = (to as f32 - heading).to_radians();
        let out = form.radius - RADIUS;
        canvas.placed(form.centre, angle, |canvas| {
            pointer(canvas, is_double, out, colour);
        });
    }
    if !form.has_map {
        canvas.ring(form.centre, RING, 1.3, FIGURES);
    }
}

/// A pointer that shows straight up, both of whose ends are so much farther `out`.
fn pointer(canvas: &mut Canvas<'_>, is_double: bool, out: f32, colour: Rgba8) {
    let mut line = |points: &[[f32; 2]]| {
        let at = |[x, along]: &[f32; 2]| pt(*x, -along - out.copysign(*along));
        let points: Vec<_> = points.iter().map(at).collect();
        canvas.path(&points, WIDTH, colour);
    };
    line(&[[-ASIDE, WINGS], [0.0, MEET], [ASIDE, WINGS]]);
    if is_double {
        let at_wings = MEET - (MEET - WINGS) * APART / ASIDE;
        for side in [-APART, APART] {
            line(&[[side, RING], [side, at_wings]]);
        }
        line(&[[0.0, MEET], [0.0, TIP]]);
        line(&[
            [-APART, -RING],
            [-APART, -JOINED],
            [APART, -JOINED],
            [APART, -RING],
        ]);
        line(&[[0.0, -JOINED], [0.0, -TAIL]]);
    } else {
        line(&[[0.0, RING], [0.0, TIP]]);
        line(&[[0.0, -RING], [0.0, -TAIL]]);
    }
}

/// Draws the windows. They say nothing of the heading and stay without one. Where no distance is known nothing
/// stands in its place. Basis: assumed.
pub(super) fn windows(canvas: &mut Canvas<'_>, shown: &[Option<Pointer>; 2]) {
    let sides = EDGES.into_iter().zip([-1.0, 1.0]);
    let sides = sides.zip(DISTANCES);
    for ((one, ((edge, way), upper)), is_double) in shown.iter().zip(sides).zip([false, true]) {
        let Some(one) = one else {
            continue;
        };
        if let Some(nm) = one.distance_nm {
            let (nm, colour) = placed::coloured(nm, MAGENTA);
            let figures = NAME.coloured(colour);
            let align = if way < 0.0 { Align::Right } else { Align::Left };
            let nm = distance(nm).unwrap_or_default();
            canvas.runs(
                pt(upper, UPPER),
                align,
                &[(figures, nm.as_str()), (figures.sized(11.8), "NM")],
            );
        }
        sign(canvas, edge, way, is_double);
        let mut next = edge + way * (SIGN + SPACE / 2.0);
        for (style, y, word) in words(one) {
            let style = if way < 0.0 {
                style.right()
            } else {
                style.left()
            };
            canvas.text(pt(next, y), style, &word);
            next += way * (canvas.width(style, &word) + SPACE);
        }
    }
}

/// What stands in the lower line, from the sign outwards. Dashes stand for what is not there.
fn words(shown: &Pointer) -> [(Text, f32, String); 3] {
    let source = match shown.source {
        Source::Satellites => "GPS",
        Source::Radio(Which::First) => "NAV1",
        Source::Radio(Which::Second) => "NAV2",
    };
    let name = match shown.name {
        Some(Name::Letters(letters)) => (*letters).to_owned(),
        Some(Name::Frequency(khz)) => {
            let hundredths = khz / 10;
            format!("{}.{:02}", hundredths / 100, hundredths % 100)
        }
        None => "---".into(),
    };
    let to = shown.to.map(|to| placed::coloured(to, MAGENTA));
    let (to, colour) = to.map_or((None, MAGENTA), |(to, colour)| (Some(to), colour));
    let to = match to.map(|to| (to + 0.5) as u16 % 360) {
        // The way straight to the north.
        Some(0) => "360\u{b0}".into(),
        Some(degrees) => format!("{degrees:03}\u{b0}"),
        None => "---\u{b0}".into(),
    };
    [
        (SOURCE, SMALL_LINE, source.into()),
        (NAME, LINE, name),
        (NAME.coloured(colour), LINE, to),
    ]
}

/// The sign of the pointer, whose tip shows `way` from the compass to the words.
fn sign(canvas: &mut Canvas<'_>, edge: f32, way: f32, is_double: bool) {
    let y = SMALL_LINE;
    let at = |along: f32, aside: f32| pt(edge + way * along, y + aside);
    if is_double {
        let wings = [at(10.0, -4.5), at(14.5, 0.0), at(10.0, 4.5)];
        canvas.path(&wings, 1.0, CYAN);
        let body = [at(12.0, -2.5), at(1.0, -2.5), at(1.0, 2.5), at(12.0, 2.5)];
        canvas.path(&body, 1.0, CYAN);
        canvas.line(at(0.0, 0.0), at(1.0, 0.0), 1.0, CYAN);
        canvas.line(at(14.5, 0.0), at(SIGN, 0.0), 1.0, CYAN);
    } else {
        let wings = [at(10.5, -4.5), at(14.5, 0.0), at(10.5, 4.5)];
        canvas.path(&wings, 1.0, CYAN);
        canvas.line(at(0.0, 0.0), at(SIGN, 0.0), 1.0, CYAN);
    }
}

#[cfg(test)]
mod tests;
