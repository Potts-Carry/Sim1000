// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What is wrong with the servos and the unit of the autopilot, between the airspeed and the attitude.
//!
//! Its place and size are derived: measured in 02177-00b#fig-7-31, where the tape of the airspeed has the
//! original size. Its corners and colours are those of 02177-03b#tab-7-6.

use sim_glass::{Canvas, FaceId, Rect, Text, pt};
use sim1000_avionics::autopilot::StatusAlert;

use super::arrow;
use crate::colours::{AMBER, BLACK, RANGE_RED, WHITE};

pub(in crate::flight_display) const PLACE: Rect = Rect::new(248.5, 89.5, 46.0, 21.5);
const ROUND: f32 = 4.0;
const WORD: Text = Text::new(FaceId::Regular, 11.5, WHITE);
/// The most that a word has, and how far from the middle it stands beside an arrow.
const WIDE: f32 = 39.0;
const ASIDE: f32 = 6.0;
/// How far from the middle that arrow stands.
const ARROW: f32 = 14.5;

/// Draws it.
pub(in crate::flight_display) fn draw(canvas: &mut Canvas<'_>, alert: StatusAlert) {
    let (word, colour, ground) = match alert {
        StatusAlert::AileronRight | StatusAlert::AileronLeft => ("AIL", BLACK, AMBER),
        StatusAlert::ElevatorDown | StatusAlert::ElevatorUp => ("ELE", BLACK, AMBER),
        StatusAlert::Roll => ("ROLL", WHITE, RANGE_RED),
        StatusAlert::Trim => ("PTRM", WHITE, RANGE_RED),
        StatusAlert::Pitch => ("PTCH", WHITE, RANGE_RED),
        StatusAlert::System => ("AFCS", WHITE, RANGE_RED),
        StatusAlert::Tested => ("PFT", BLACK, WHITE),
        StatusAlert::TestFailed => ("PFT", WHITE, RANGE_RED),
    };
    // Only the white one has an edge, without which it would be none on a bright sky.
    let edge = (alert == StatusAlert::Tested).then_some((1.5, BLACK));
    canvas.rounded(PLACE, ROUND, Some(ground), edge);
    // An arrow stands at the side to which the ailerons go, and before the word for the elevator.
    let (side, way) = match alert {
        StatusAlert::AileronRight => (1.0, [1.0, 0.0]),
        StatusAlert::AileronLeft => (-1.0, [-1.0, 0.0]),
        StatusAlert::ElevatorDown => (-1.0, [0.0, 1.0]),
        StatusAlert::ElevatorUp => (-1.0, [0.0, -1.0]),
        _ => (0.0, [0.0, 0.0]),
    };
    let middle = PLACE.centre();
    let at = pt(middle.x - side * ASIDE, middle.y);
    canvas.text_within(at, WORD.coloured(colour), WIDE, word);
    if side != 0.0 {
        arrow(canvas, pt(middle.x + side * ARROW, middle.y), way, colour);
    }
}

#[cfg(test)]
mod tests;
