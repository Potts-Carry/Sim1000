// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The distance of a new point on the way of the flight plan while the crew enters it.
//!
//! No figure shows it. That it looks as a question does, with the entry in the place of the answers, is assumed.

use sim_glass::{Align, Canvas, Rect, pt};
use sim1000_avionics::setup_page::NumberEntry;

use super::VALUE;
use crate::colours::WHITE;
use crate::{entry, question};

const HIGH: f32 = 19.0;
/// The letters of the unit.
const UNIT: f32 = 11.0;

/// Draws it over `field`, with the name of the point from which it is measured.
pub(super) fn draw(
    canvas: &mut Canvas<'_>,
    field: Rect,
    of: &str,
    (nm, is_dark): (&NumberEntry, bool),
) {
    question::draw(canvas, field, ["Create ATK Offset Waypoint", ""], None);
    let (name, unit) = (VALUE.coloured(WHITE), VALUE.sized(UNIT));
    let (letters, of) = (entry::letters(nm, is_dark), format!("{of} "));
    let wide = [
        canvas.width(name, &of),
        entry::wide(canvas, VALUE, &letters),
        canvas.width(unit, "NM"),
    ];
    let y = field.y + question::ANSWERS_Y;
    let left = field.centre().x - wide.iter().sum::<f32>() / 2.0;
    canvas.runs(pt(left, y), Align::Left, &[(name, &of)]);
    let end = left + wide[0] + wide[1];
    entry::draw_letters(canvas, [end, y], (VALUE, HIGH), letters);
    entry::beside(canvas, pt(end, y), [VALUE, unit], "NM");
}
