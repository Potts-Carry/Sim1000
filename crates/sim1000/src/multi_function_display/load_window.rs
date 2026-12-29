// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window that puts a frequency of the page into a radio.
//!
//! Its places and sizes are derived: measured in 02177-03b#fig-4-5, whose lines are as far apart as those of the
//! frequencies on the page, so that a pixel of it is taken for a unit. That it stands in the middle of the display
//! is assumed.

use sim_glass::{Canvas, FaceId, LayerId, Rect, Text, pt};
use sim1000_avionics::load_frequency::LoadWindow;
use sim1000_avionics::radios::Which;
use sim1000_avionics::tuning::Kind;

use super::menu::{EDGE, EDGE_WIDTH, GROUND};
use super::named_box;
use super::waypoint_window::BOX;
use crate::colours::{BLACK, CYAN, WHITE};
use crate::screen::SCREEN;

const WIDE: f32 = 370.0;
const HIGH: f32 = 274.0;
pub(super) const FIELD: Rect =
    Rect::new((SCREEN.w - WIDE) / 2.0, (SCREEN.h - HIGH) / 2.0, WIDE, HIGH);
const MIDDLE: f32 = FIELD.x + WIDE / 2.0;
const TITLE_Y: f32 = FIELD.y + 21.5;
const LIST: Rect = Rect::new(FIELD.x + 19.5, FIELD.y + 46.0, 331.5, 138.5);
const NAME_X: f32 = FIELD.x + 41.5;
/// The first line, how far the next one is below it, where the letters begin and how far they may go.
const FIRST: f32 = FIELD.y + 69.5;
const PITCH: f32 = 30.0;
const LEFT: f32 = FIELD.x + 28.0;
const ROOM: f32 = 316.0;
/// How high the ground of the line that is highlighted is, and how far it goes beyond the words.
const LIT: f32 = 24.0;
const AROUND: f32 = 2.0;
const FOOT: [(f32, &str); 2] = [
    (215.5, "Press the FMS CRSR knob to"),
    (245.5, "return to base page"),
];
const TITLE: Text = Text::new(FaceId::Regular, 13.0, WHITE);
const LINE: Text = Text::new(FaceId::Regular, 15.0, WHITE);

/// The frequency as the window writes it: a zero as the third figure is left out.
fn megahertz(khz: u32) -> String {
    let (whole, rest) = (khz / 1_000, khz % 1_000);
    if rest.is_multiple_of(10) {
        format!("{whole}.{:02}", rest / 10)
    } else {
        format!("{whole}.{rest:03}")
    }
}

pub(super) fn draw(canvas: &mut Canvas<'_>, window: &LoadWindow) {
    canvas.layer(LayerId::Annunciation);
    let edge = FIELD.inset(EDGE_WIDTH / 2.0);
    canvas.rounded(edge, 5.0, Some(GROUND), Some((EDGE_WIDTH, EDGE)));
    canvas.text(pt(MIDDLE, TITLE_Y), TITLE, "Load Frequency");
    named_box::draw_in(canvas, &BOX, "Options", NAME_X, LIST);
    let khz = megahertz(window.khz);
    let kind = match window.kind {
        Kind::Com => "COM",
        Kind::Nav => "NAV",
    };
    let mut y = FIRST;
    for (line, place) in LoadWindow::places().into_iter().enumerate() {
        let number = match place.radio {
            Which::First => 1,
            Which::Second => 2,
        };
        let words = if place.is_active {
            format!("XFER {khz} to {kind}{number} Active")
        } else {
            format!("Load {khz} to {kind}{number} Standby")
        };
        let is_lit = line == window.highlighted;
        if is_lit {
            let wide = canvas.width(LINE, &words).min(ROOM) + 2.0 * AROUND;
            canvas.fill(Rect::new(LEFT - AROUND, y - LIT / 2.0, wide, LIT), CYAN);
        }
        let colour = if is_lit { BLACK } else { WHITE };
        canvas.text_within(pt(LEFT, y), LINE.coloured(colour).left(), ROOM, &words);
        y += PITCH;
    }
    for (down, words) in FOOT {
        canvas.text(pt(MIDDLE, FIELD.y + down), LINE, words);
    }
}

#[cfg(test)]
mod tests;
