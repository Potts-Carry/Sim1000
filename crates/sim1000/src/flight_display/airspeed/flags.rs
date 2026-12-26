// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The flags of the speeds that the crew refers to, at the right of the tape.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-2-5, to about half a unit. What is listed below
//! the beginning of the scale is assumed: the guide says which speeds and in which order, and shows no
//! picture of it.

use sim_glass::{Canvas, FaceId, Text, pt};
use sim1000_avionics::speed_references::{OF_THE_172S, Reference, SPEEDS};

use super::{FIELD, RIGHT, TAPE};
use crate::colours::{CYAN, POINTER};
use crate::flight_display::Scales;

/// The tip of a flag, where its body begins and ends, and half its height.
const TIP: f32 = FIELD.x + FIELD.w + 6.0;
const BODY: [f32; 2] = [TIP + 6.0, TIP + 18.0];
const HALF: f32 = 9.0;
/// The middle of its letter.
const LETTER: f32 = TIP + 12.0;
const LETTERS: Text = Text::new(FaceId::Regular, 11.0, CYAN);
/// The list at the lower end of the tape: the middle of its last line above that end, from one line to the
/// next, and its figures.
const LAST: f32 = 12.0;
const PITCH: f32 = 20.0;
const FIGURES: Text = Text::new(FaceId::Regular, 14.0, CYAN).right();

/// The flags that are on, each with its speed, from the highest.
fn on(speeds: &[Reference; SPEEDS]) -> Vec<(u16, &'static str)> {
    let all = OF_THE_172S.iter().zip(speeds);
    let on = all.filter(|(_, set)| set.is_on);
    let mut on: Vec<_> = on.map(|(speed, set)| (set.knots, speed.letter)).collect();
    on.sort_by_key(|(knots, _)| std::cmp::Reverse(*knots));
    on
}

fn flag(canvas: &mut Canvas<'_>, y: f32, letter: &str) {
    let [from, to] = BODY;
    let corners = [
        pt(TIP, y),
        pt(from, y - HALF),
        pt(to, y - HALF),
        pt(to, y + HALF),
        pt(from, y + HALF),
    ];
    canvas.polygon(&corners, POINTER);
    canvas.text(pt(LETTER, y), LETTERS, letter);
}

/// Draws a flag at each speed that is in view, with `now` at the pointer.
pub(super) fn draw(
    canvas: &mut Canvas<'_>,
    scales: &Scales,
    now: f32,
    speeds: &[Reference; SPEEDS],
) {
    for (knots, letter) in on(speeds) {
        let y = TAPE.place(scales, now, f32::from(knots));
        if (FIELD.y..=FIELD.bottom()).contains(&y) {
            flag(canvas, y, letter);
        }
    }
}

/// Lists the speeds at the lower end of the tape, where nothing else is as long as the scale has not begun.
pub(super) fn list(canvas: &mut Canvas<'_>, speeds: &[Reference; SPEEDS]) {
    let mut y = FIELD.bottom() - LAST;
    for (knots, letter) in on(speeds).into_iter().rev() {
        canvas.text(pt(RIGHT, y), FIGURES, &knots.to_string());
        flag(canvas, y, letter);
        y -= PITCH;
    }
}

#[cfg(test)]
mod tests;
