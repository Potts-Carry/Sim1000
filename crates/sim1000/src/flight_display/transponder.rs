// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The box of the transponder at the lower edge, left of the time.
//!
//! Places, sizes and the ground are derived: measured in 02177-03b#fig-5-83, which has the original
//! size, to about half a unit; the words and their colours in #fig-4-22 to #fig-4-27 and #fig-4-38.

use avionics_base::transponder::Mode;
use sim_glass::{Canvas, FaceId, LayerId, Rect, Rgba8, Text, pt};
use sim1000_avionics::transponder::{Pair, ShownMode, TransponderStatus};

use crate::colours::{AMBER, BAR_TOP, BLACK, CYAN, GREEN, LOST, WHITE};

/// The whole box.
pub(super) const FIELD: Rect = Rect::new(719.0, 715.0, 180.0, 22.0);
/// Where the name, the code and the mode begin, and the middle of their letters.
const NAME: [f32; 2] = [723.5, 727.0];
const CODE: [f32; 2] = [777.0, 725.8];
const MODE: f32 = 831.8;
/// How high the ground of the cursor of the knob is, which stands behind two digits as in the windows. Basis:
/// assumed.
const CURSOR: f32 = 18.0;
/// The middle of the sign of a reply.
const REPLY: [f32; 2] = [885.3, 724.6];

const SMALL: Text = Text::new(FaceId::Regular, 11.0, WHITE);
const LARGE: Text = Text::new(FaceId::Regular, 14.0, WHITE);

/// Draws the box. Without a `status` the transponder has failed.
pub(super) fn draw(canvas: &mut Canvas<'_>, status: Option<&TransponderStatus>) {
    canvas.layer(LayerId::Annunciation);
    let Some(status) = status else {
        LOST.field(canvas, FIELD);
        LOST.cross(canvas, FIELD);
        canvas.text(FIELD.centre(), LARGE.coloured(AMBER), "XPDR FAIL");
        return;
    };
    canvas.fill(FIELD, BAR_TOP);
    let [x, y] = NAME;
    canvas.text(pt(x, y), SMALL.left(), "XPDR");
    let quiet =
        status.on_ground || !matches!(status.mode, ShownMode::Mode(Mode::On | Mode::Altitude));
    let colour = if quiet { WHITE } else { GREEN };
    // Of a code that is being entered a line stands for each digit that is missing. Basis: assumed.
    let digit = |digit: Option<u8>| digit.map_or("_".into(), |digit| digit.to_string());
    let code: String = status.code.into_iter().map(digit).collect();
    let [x, y] = CODE;
    if let Some(cursor) = status.cursor {
        in_pairs(canvas, &code, cursor, colour);
    } else {
        canvas.text(pt(x, y), LARGE.coloured(colour).left(), &code);
    }
    let (mode, colour) = match status.mode {
        _ if status.identifies => ("Ident", GREEN),
        ShownMode::Off => ("OFF", colour),
        ShownMode::Test => ("TEST", colour),
        ShownMode::Mode(Mode::Standby) => ("STBY", colour),
        ShownMode::Mode(Mode::On) => ("On", colour),
        ShownMode::Mode(Mode::Altitude) => ("ALT", colour),
    };
    canvas.text(pt(MODE, y), LARGE.coloured(colour).left(), mode);
    if status.replies {
        let [x, y] = REPLY;
        canvas.text(pt(x, y), SMALL.sized(8.5), "R");
    }
}

/// Draws the code with the cursor on two of its digits.
fn in_pairs(canvas: &mut Canvas<'_>, code: &str, cursor: Pair, colour: Rgba8) {
    let [mut x, y] = CODE;
    let (first, last) = code.split_at_checked(2).unwrap_or_default();
    for (pair, digits) in [(Pair::First, first), (Pair::Last, last)] {
        let wide = canvas.width(LARGE, digits);
        let is_here = pair == cursor;
        if is_here {
            canvas.fill(Rect::new(x, y - CURSOR / 2.0, wide, CURSOR), CYAN);
        }
        let colour = if is_here { BLACK } else { colour };
        canvas.text(pt(x, y), LARGE.coloured(colour).left(), digits);
        x += wide;
    }
}

#[cfg(test)]
mod tests;
