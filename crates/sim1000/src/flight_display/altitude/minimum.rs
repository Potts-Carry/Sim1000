// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The minimum altitude: its box at the lower left of the altimeter, and its bug on the tape.
//!
//! Places, sizes and the shape are derived: measured in 02177-03b#fig-2-50 and, for one that is corrected for
//! the temperature, in #fig-5-79, to about half a unit. That the box has feet also beside a tape in meters is
//! assumed.

use sim_glass::{Align, Canvas, FaceId, Rect, Rgba8, Text, pt};
use sim1000_avionics::minimum_altitude::{MinimumAltitude, Stage};

use super::FIELD;
use crate::colours::{AMBER, BOX, CYAN, MAGENTA, WHITE};
use crate::flight_display::missing;

const PLACE: Rect = Rect::new(589.0, 455.5, 108.0, 26.0);
/// Where the two words of the name begin, their middle and their size.
const KIND: ([f32; 2], f32) = ([593.5, 461.5], 8.8);
const NAME: ([f32; 2], f32) = ([594.5, 473.8], 10.6);
/// Where the unit ends, and the middle of the figures.
const FIGURES: [f32; 2] = [694.6, 468.0];
/// The bug: the bar from its left to its right edge, and the tip of the notch outside and inside.
const BAR: [f32; 2] = [720.1, 723.9];
const TIP: [f32; 2] = [711.5, 715.0];
/// Half its height, and half that of the notch at the left and at the right edge of the bar.
const HALF: f32 = 21.5;
const NOTCH: [f32; 2] = [6.2, 5.5];

/// The colour of box and bug. The guide has cyan for one that is corrected too, and its figure magenta; that
/// the bug has it then is assumed.
const fn colour(shown: MinimumAltitude) -> Rgba8 {
    match shown.stage {
        Stage::Set if shown.compensated.is_some() => MAGENTA,
        Stage::Set => CYAN,
        Stage::Near => WHITE,
        Stage::Reached => AMBER,
    }
}

/// Draws the box.
pub(super) fn boxed(canvas: &mut Canvas<'_>, shown: MinimumAltitude) {
    canvas.rounded(PLACE, 4.0, Some(BOX), None);
    let kind = if shown.compensated.is_some() {
        "COMP"
    } else {
        "BARO"
    };
    for (([x, y], size), word) in [(KIND, kind), (NAME, "MIN")] {
        let style = Text::new(FaceId::Regular, size, WHITE).left();
        canvas.text(pt(x, y), style, word);
    }
    let style = Text::new(FaceId::Regular, 14.5, colour(shown));
    let unit = style.sized(11.0);
    let [x, y] = FIGURES;
    let Some(feet) = shown.told_at() else {
        canvas.runs(pt(x, y), Align::Right, &[(unit, "FT")]);
        let end = x - canvas.width(unit, "FT") - 2.0;
        return missing::draw(canvas, pt(end, y), 4, style.colour);
    };
    let runs = [(style, &*feet.to_string()), (unit, "FT")];
    canvas.runs(pt(x, y), Align::Right, &runs);
}

/// Draws the bug on the tape, where an altitude in feet lies as `of` tells. Beyond the tape it is not seen.
pub(super) fn bug(canvas: &mut Canvas<'_>, shown: MinimumAltitude, of: impl Fn(f64) -> f32) {
    let Some(y) = shown.told_at().map(|feet| of(feet.into())) else {
        return;
    };
    let colour = colour(shown);
    let ([left, right], [outside, inside]) = (BAR, TIP);
    let [low, high] = NOTCH;
    canvas.clipped(FIELD, |canvas| {
        for side in [-1.0, 1.0] {
            let at = |x, away: f32| pt(x, y + side * away);
            let bar = [
                at(left, low),
                at(left, HALF),
                at(right, HALF),
                at(right, high),
            ];
            canvas.polygon(&bar, colour);
            let notch = [
                at(outside, 0.0),
                at(left, low),
                at(right, high),
                at(inside, 0.0),
            ];
            canvas.polygon(&notch, colour);
        }
    });
}

#[cfg(test)]
mod tests;
