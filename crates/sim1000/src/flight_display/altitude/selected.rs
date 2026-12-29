// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The selected altitude: its box above the tape, and its bug on the tape.

use glass_instruments::{Outer, plate};
use sim_glass::{Align, Canvas, Rect, Rgba8, pt};
use sim1000_avionics::selected_altitude::{SelectedAltitude, Stage};

use super::{FIELD, ROUND, SMALL, TALL, parts};
use crate::colours::{AMBER, BLACK, BOX, CYAN};

/// The box, and the middle of its figures.
pub(super) const PLACE: Rect = Rect::new(703.5, 83.0, 105.0, 32.0);
const FIGURES_AT: [f32; 2] = [763.3, 100.0];
/// The lines that stand there while nothing is selected: the first one, and from one to the next.
const LINE: Rect = Rect::new(732.5, 101.0, 9.6, 1.8);
const LINES: [f32; 4] = [0.0, 12.3, 24.6, 36.9];

/// A bug: its left and its right edge, how far its notch goes in, and half the height of both.
struct Bug {
    left: f32,
    right: f32,
    tip: f32,
    half: f32,
    notch: f32,
}

/// The one that names the box.
const NAMING: Bug = Bug {
    left: 710.0,
    right: 718.0,
    tip: 714.0,
    half: 8.0,
    notch: 4.0,
};
/// The one on the tape. The tip of the pointer fits into its notch.
const ON_TAPE: Bug = Bug {
    left: 705.0,
    right: 716.5,
    tip: 709.5,
    half: 13.5,
    notch: 6.5,
};

impl Bug {
    fn draw(&self, canvas: &mut Canvas<'_>, y: f32, colour: Rgba8) {
        for side in [-1.0, 1.0] {
            let corners = [
                pt(self.tip, y),
                pt(self.right, y + side * self.notch),
                pt(self.right, y + side * self.half),
                pt(self.left, y + side * self.half),
                pt(self.left, y),
            ];
            canvas.polygon(&corners, colour);
        }
    }
}

/// Draws the box, which is there also without an altitude. A unit of height has `feet`.
pub(super) fn boxed(canvas: &mut Canvas<'_>, shown: &SelectedAltitude, feet: f64) {
    let (ground, colour) = match shown.stage {
        Stage::Far | Stage::Reached => (BOX, CYAN),
        Stage::Approaching => (CYAN, BLACK),
        Stage::Left => (BOX, AMBER),
    };
    canvas.polygon(&plate(PLACE, Outer::Right, ROUND, [true, false]), ground);
    let [x, y] = FIGURES_AT;
    NAMING.draw(canvas, y, colour);
    let Some(selected) = shown.feet else {
        for from in LINES {
            canvas.fill(Rect::new(LINE.x + from, LINE.y, LINE.w, LINE.h), colour);
        }
        return;
    };
    if !shown.is_dark {
        let (tall, small) = parts((f64::from(selected) / feet).round() as f32);
        let runs = [
            (TALL.coloured(colour), tall.as_str()),
            (SMALL.coloured(colour), &small),
        ];
        canvas.runs(pt(x, y), Align::Centre, &runs);
    }
}

/// Draws the bug on the tape with its middle at `y`. Of one that is held at the edge half is seen.
pub(super) fn bug(canvas: &mut Canvas<'_>, y: f32) {
    canvas.clipped(FIELD, |canvas| ON_TAPE.draw(canvas, y, CYAN));
}

#[cfg(test)]
mod tests;
