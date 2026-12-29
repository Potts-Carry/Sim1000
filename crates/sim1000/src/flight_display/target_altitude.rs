// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The altitude to which the plan leads down, above the scale of the vertical speed.
//!
//! Its place and its size are derived: measured in 02177-03b#fig-7-15, which has the original size, and in
//! #fig-2-15, to about half a unit.

use sim_glass::{Canvas, FaceId, LayerId, Rect, Text, pt};
use sim1000_avionics::altitude_entry::CrossingAltitude;
use sim1000_avionics::flight_display::{FlightDisplay, HeightUnit};

use crate::colours::{BOX, MAGENTA};
use crate::plan_list::altitude::written;

/// The box, and the middle of its figures.
pub(super) const FIELD: Rect = Rect::new(808.8, 83.0, 67.7, 22.5);
const FIGURES: Text = Text::new(FaceId::Regular, 15.0, MAGENTA).in_cells(11.9);
const FIGURES_AT: [f32; 2] = [842.8, 94.6];
const FEET_PER_METER: f64 = 1.0 / 0.3048;

/// Draws it while there is one. At an unusual attitude it goes: requirement PFD-225.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &FlightDisplay) {
    let Some(path) = shown.navigation.way_down.filter(|_| !shown.is_unusual) else {
        return;
    };
    // Basis of meters: assumed, and so is that a flight level stands as the crew has entered it.
    let height = match (path.target, shown.height_unit) {
        (CrossingAltitude::Feet(ft), HeightUnit::Meters) => {
            CrossingAltitude::Feet(ft / FEET_PER_METER)
        }
        (target, _) => target,
    };
    let (height, _) = written(height);
    canvas.layer(LayerId::Annunciation);
    canvas.rounded(FIELD, 4.0, Some(BOX), None);
    let [x, y] = FIGURES_AT;
    canvas.text(pt(x, y), FIGURES, &height);
}

#[cfg(test)]
mod tests;
