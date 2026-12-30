// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What stands above the airspeed: the one that the autopilot keeps, which has a bug on the tape too, or the
//! word that a limit is reached.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-7-9, #fig-7-30 and #fig-7-31, which have the original
//! size, to about half a unit.

use glass_instruments::{Outer, plate};
use sim_glass::{Align, Canvas, FaceId, Rect, Text, pt};
use sim1000_avionics::autopilot::AirspeedSign;

use super::super::autopilot::whole;
use super::super::bug::Bug;
use super::{FIELD, ROUND};
use crate::colours::{AMBER, BLACK, BOX, CYAN};

/// The box of the airspeed that is kept, and the middle of its figures.
pub(super) const PLACE: Rect = Rect::new(FIELD.x, 83.0, FIELD.w, 32.0);
const FIGURES_AT: [f32; 2] = [204.0, 100.0];
const FIGURES: Text = Text::new(FaceId::Regular, 15.0, CYAN).in_cells(12.0);
const UNIT: Text = Text::new(FaceId::Regular, 11.0, CYAN);
const NAMING: Bug = Bug {
    back: 168.5,
    open: 161.5,
    tip: 165.0,
    half: 6.8,
    notch: 3.4,
};
/// The one on the tape. The tip of the pointer fits into its notch.
const ON_TAPE: Bug = Bug {
    back: 239.5,
    open: 230.5,
    tip: 236.7,
    half: 10.3,
    notch: 4.0,
};
/// The plate of the word, which is above the tape and not a part of it.
const WARNED: Rect = Rect::new(FIELD.x, 84.5, FIELD.w, 30.5);
const WORD: Text = Text::new(FaceId::Regular, 14.3, BLACK);

/// Draws what stands above the tape.
pub(super) fn above(canvas: &mut Canvas<'_>, sign: AirspeedSign) {
    let word = match sign {
        AirspeedSign::Kept(knots) => return boxed(canvas, knots),
        AirspeedSign::TooFast => "MAXSPD",
        AirspeedSign::TooSlow => "MINSPD",
    };
    canvas.rounded(WARNED, 3.0, Some(AMBER), None);
    canvas.text(WARNED.centre(), WORD, word);
}

fn boxed(canvas: &mut Canvas<'_>, knots: f64) {
    canvas.polygon(&plate(PLACE, Outer::Left, ROUND, [true, false]), BOX);
    let [x, y] = FIGURES_AT;
    NAMING.draw(canvas, y, CYAN);
    let figures = whole(knots);
    let runs = [(FIGURES, figures.as_str()), (UNIT, "KT")];
    canvas.runs(pt(x, y), Align::Centre, &runs);
}

/// Draws the bug on the tape with its middle at `y`. Of one that is held at the edge half is seen.
pub(super) fn bug(canvas: &mut Canvas<'_>, y: f32) {
    canvas.clipped(FIELD, |canvas| ON_TAPE.draw(canvas, y, CYAN));
}

#[cfg(test)]
mod tests;
