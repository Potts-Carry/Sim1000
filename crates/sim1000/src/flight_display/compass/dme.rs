// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window of the distance measuring equipment beside the compass.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-2-21, #fig-4-15 and #fig-4-20, which have the
//! original size, to about half a unit. Where it stands beside the card with a map is assumed: no figure shows both.

use sim_glass::{Align, Canvas, FaceId, Rect, Rgba8, Text, pt};
use sim1000_avionics::bearings::dme::DmeInfo;

use super::form::Form;
use crate::colours::{CYAN, WHITE};
use crate::flight_display::navigation_status::distance;

/// The box beside the whole card.
const WHOLE: Rect = Rect::new(246.0, 601.5, 70.0, 80.0);
/// The same beside the card with a map, moved left so that it clears the rim at 285.5. Basis: assumed.
const ON_MAP: Rect = Rect::new(213.0, 601.5, 70.0, 80.0);
const ROUND: f32 = 5.0;
const GROUND: Rgba8 = Rgba8::rgb(55, 57, 54);
const PAD: f32 = 3.0;
/// Middle of each of the four lines from the top of the box (tops and bottoms: 6.5–15.5, 23–34, 42–56, 62–76).
const LABEL_Y: f32 = 11.0;
const MODE_Y: f32 = 28.5;
const FREQ_Y: f32 = 49.0;
const DIST_Y: f32 = 69.0;

const SMALL: Text = Text::new(FaceId::Regular, 11.8, WHITE).left();
const FREQ: Text = Text::new(FaceId::Regular, 13.5, CYAN).left();
const DIST: Text = Text::new(FaceId::Regular, 13.5, WHITE).left();
const UNIT: Text = Text::new(FaceId::Regular, 10.5, WHITE).left();

/// The box where the window stands for this `form`.
pub(super) const fn box_for(form: &Form) -> Rect {
    if form.has_map { ON_MAP } else { WHOLE }
}

/// Draws the window if it is shown.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: Option<DmeInfo>, form: &Form) {
    let Some(info) = shown else {
        return;
    };
    let field = box_for(form);
    canvas.rounded(field, ROUND, Some(GROUND), None);
    let x = field.x + PAD;
    canvas.text(pt(x, field.y + LABEL_Y), SMALL, "DME");
    canvas.text(
        pt(x, field.y + MODE_Y),
        SMALL.coloured(CYAN),
        info.mode.label(),
    );
    let freq = frequency(info.khz);
    canvas.text(pt(x, field.y + FREQ_Y), FREQ, &freq);
    let nm = info
        .distance_nm
        .and_then(distance)
        .unwrap_or_else(|| "--.-".into());
    canvas.runs(
        pt(x, field.y + DIST_Y),
        Align::Left,
        &[(DIST, nm.as_str()), (UNIT, "NM")],
    );
}

/// A VHF frequency in megahertz to hundredths, or dashes when unreceived.
fn frequency(khz: Option<u32>) -> String {
    match khz {
        Some(khz) => {
            let hundredths = khz / 10;
            format!("{}.{:02}", hundredths / 100, hundredths % 100)
        }
        None => "---.--".into(),
    }
}

#[cfg(test)]
mod tests;
