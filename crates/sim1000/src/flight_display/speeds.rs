// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The boxes under the tape of the airspeed: the speed over the ground, and the true airspeed.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-5-83, to about half a unit, and those of reversion in
//! #fig-1-6, to about two.

use avionics_base::readings::Knots;
use glass_instruments::{Outer, plate};
use sim_glass::{Canvas, FaceId, LayerId, Rect, Text, pt};
use sim1000_avionics::flight_display::FlightDisplay;

use super::airspeed;
use crate::colours::{LOST, POINTER, WHITE};
use crate::placed;

/// The box under the tape, and the one beside it.
const TRUE: Rect = Rect::new(
    airspeed::FIELD.x,
    airspeed::FIELD.y + airspeed::FIELD.h,
    airspeed::FIELD.w,
    26.5,
);
const GROUND: Rect = Rect::new(63.8, 454.0, 86.0, 26.2);
/// In reversion the engine strip is there, and the box stands below the other one.
const BELOW: Rect = Rect::new(TRUE.x, 488.0, TRUE.w, GROUND.h);
/// Radius of the round corners.
const ROUND: f32 = 5.0;
/// The middle of the letters and of the figures below the upper edge of the ground speed's box, and that of
/// the unit, which stands on the line of the figures. Beside each other both boxes have one line.
const LINE: f32 = 13.0;
const UNIT_LINE: f32 = LINE + 2.0;
/// The most that has room.
const MOST: f64 = 999.0;

const NAME: Text = Text::new(FaceId::Regular, 9.0, WHITE).left();
const FIGURES: Text = Text::new(FaceId::Regular, 15.7, WHITE).right();
const UNIT: Text = Text::new(FaceId::Regular, 11.8, WHITE).right();

/// The box of the ground speed.
const fn ground(shown: &FlightDisplay) -> Rect {
    if shown.engine.is_some() {
        BELOW
    } else {
        GROUND
    }
}

/// Both boxes.
pub(super) const fn field(shown: &FlightDisplay) -> Rect {
    let ground = ground(shown);
    let right = TRUE.x + TRUE.w;
    Rect::new(
        ground.x,
        GROUND.y,
        right - ground.x,
        ground.y + ground.h - GROUND.y,
    )
}

/// Draws both boxes. At an unusual attitude the true airspeed goes.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &FlightDisplay) {
    let ground = ground(shown);
    canvas.layer(LayerId::Tapes);
    canvas.rounded(ground, ROUND, Some(POINTER), None);
    if !shown.is_unusual {
        let strip = plate(TRUE, Outer::Left, ROUND, [false, true]);
        canvas.polygon(&strip, POINTER);
    }
    let (over_ground, colour) = placed::coloured(shown.over_ground.speed, WHITE);
    let boxes = [
        ((ground, ground.y), "GS", over_ground, colour),
        ((TRUE, GROUND.y), "TAS", shown.outside.true_airspeed, WHITE),
    ];
    let count = if shown.is_unusual { 1 } else { boxes.len() };
    for ((field, top), name, speed, colour) in boxes.into_iter().take(count) {
        let known = speed.valid().filter(|speed| speed.0 <= MOST);
        let Some(Knots(speed)) = known else {
            LOST.field(canvas, field);
            LOST.cross(canvas, field);
            continue;
        };
        canvas.text(pt(field.x + 2.0, top + LINE), NAME.coloured(colour), name);
        let right = field.right() - 1.5;
        canvas.text(pt(right, top + UNIT_LINE), UNIT.coloured(colour), "KT");
        let figures = pt(right - canvas.width(UNIT, "KT") - 1.0, top + LINE);
        canvas.text(figures, FIGURES.coloured(colour), &format!("{speed:.0}"));
    }
}

#[cfg(test)]
mod tests;
