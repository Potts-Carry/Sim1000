// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Who answers on the frequency on which the crew talks, below the box of the radios for talking.
//!
//! Places, sizes and the colour are derived: measured in 02177-03b#fig-4-1, which has the original size, to
//! about half a unit.

use sim_glass::{Canvas, FaceId, LayerId, Rect, Text, pt};
use sim1000_avionics::flight_display::FlightDisplay;

use crate::colours::{BAR_LOW, GREEN};
use crate::screen::SCREEN;

/// The ground, which goes to the edge of the screen.
pub(super) const FIELD: Rect = Rect::new(774.0, 59.0, SCREEN.w - 774.0, 21.5);
/// The middle of the name, and how wide it may be.
const NAME: [f32; 2] = [898.0, 69.5];
const ROOM: f32 = 210.0;
/// From the end of the name to the sign that others have the frequency too.
const GAP: f32 = 5.0;

const WORDS: Text = Text::new(FaceId::Regular, 14.5, GREEN);

/// Draws the name, if there is one.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &FlightDisplay) {
    let Some(facility) = &shown.facility else {
        return;
    };
    canvas.layer(LayerId::Annunciation);
    canvas.fill(FIELD, BAR_LOW);
    let service = facility.service.to_uppercase();
    let name = format!("{} {service}", facility.airport);
    let [x, y] = NAME;
    canvas.text_within(pt(x, y), WORDS, ROOM, &name);
    if facility.has_others {
        let half = canvas.width(WORDS, &name).min(ROOM) / 2.0;
        canvas.text(pt(x + half + GAP, y), WORDS.left(), "+");
    }
}

#[cfg(test)]
mod tests;
