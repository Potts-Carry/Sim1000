// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What stands over the attitude, or in its place, while its unit aligns itself or has to be calibrated.
//!
//! Places and sizes are derived: measured in 02177-03b#tab-1-1 by the radius of the arc, to about a unit.

use sim_glass::{Canvas, FaceId, LayerId, Rect, Text, pt};
use sim1000_avionics::attitude_notice::AttitudeNotice;

use super::NOSE;
use crate::colours::{AMBER, BLACK, WHITE};

const WORDS: Text = Text::new(FaceId::Regular, 17.0, WHITE);
/// How far above the nose the words of an alignment have their middle, and how wide they are at most.
const ALIGNS: f32 = 48.3;
const WIDEST: f32 = 370.0;
/// The box of the other words.
const CALIBRATE: Rect = Rect::new(NOSE.x - 152.0, NOSE.y - 98.6, 304.0, 26.4);
const ROUND: f32 = 2.0;
const WIDTH: f32 = 251.0;

/// Writes it.
pub(super) fn draw(canvas: &mut Canvas<'_>, notice: AttitudeNotice) {
    canvas.layer(LayerId::Annunciation);
    let at = pt(NOSE.x, NOSE.y - ALIGNS);
    match notice {
        AttitudeNotice::StandStill => {
            canvas.text_within(at, WORDS, WIDEST, "AHRS ALIGN: Remain Stationary");
        }
        AttitudeNotice::WingsLevel => {
            canvas.text_within(at, WORDS, WIDEST, "AHRS ALIGN: Keep Wings Level");
        }
        AttitudeNotice::Calibrate => {
            canvas.rounded(CALIBRATE, ROUND, Some(AMBER), None);
            let words = WORDS.coloured(BLACK);
            canvas.text_within(CALIBRATE.centre(), words, WIDTH, "CALIBRATE AHRS/MAG");
        }
    }
}

#[cfg(test)]
mod tests;
