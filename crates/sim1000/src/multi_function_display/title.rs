// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The box at the top in the middle: the data bar, and under it the title of the page.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-5-3 and #fig-5-5, in which a pixel is a unit,
//! to about half a unit.

use glass_instruments::whole_degrees;
use sim_glass::{Align, Canvas, FaceId, LayerId, Rect, Text, pt};
use sim1000_avionics::multi_function_display::{Datum, MultiFunctionDisplay};

use crate::bar::{self, FOOT};
use crate::colours::{CYAN, LABEL, MAGENTA};
use crate::screen::SCREEN;

/// The whole box.
pub(super) const FIELD: Rect = Rect::new(250.5, 0.0, 523.0, FOOT);
/// Where the name of the first field begins, how far its figures lie from there, and the next field.
const FIRST: f32 = 254.0;
const FIGURES_FROM: f32 = 34.6;
const PITCH: f32 = 128.0;
/// The middle of the letters of the fields.
const Y: f32 = 14.2;
/// The middle of the title.
const TITLE_Y: f32 = 41.0;

const NAME: Text = Text::new(FaceId::Regular, 12.2, LABEL).left();
const FIGURES: Text = Text::new(FaceId::Regular, 14.0, MAGENTA);
/// The letters of a unit behind the figures.
const UNIT: Text = FIGURES.sized(10.0);
const TITLE: Text = Text::new(FaceId::Regular, 14.0, CYAN);

/// Draws the box.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &MultiFunctionDisplay) {
    canvas.layer(LayerId::Annunciation);
    bar::ground(canvas, [FIELD.x, FIELD.right()], SCREEN);
    let mut left = FIRST;
    for datum in &shown.data {
        let (name, figures, unit) = written(datum);
        canvas.text(pt(left, Y + 1.0), NAME, name);
        let runs = [(FIGURES, figures.as_str()), (UNIT, unit)];
        canvas.runs(pt(left + FIGURES_FROM, Y), Align::Left, &runs);
        left += PITCH;
    }
    if !shown.title.is_empty() {
        // The original has a longer dash, which the letters here do not have.
        let title = format!("{} - {}", shown.group.name(), shown.title);
        let at = pt(FIELD.centre().x, TITLE_Y);
        canvas.text_within(at, TITLE, FIELD.w - 20.0, &title);
    }
}

/// The name of a field, its figures and their unit. In the place of figures that are not known there
/// are lines.
fn written(datum: &Datum) -> (&'static str, String, &'static str) {
    let degrees = |bearing: Option<f64>| {
        let degrees = bearing.and_then(|bearing| whole_degrees(bearing as f32));
        degrees.map_or_else(
            || "___\u{b0}".to_owned(),
            |degrees| format!("{degrees:03}\u{b0}"),
        )
    };
    match datum {
        Datum::GroundSpeed(speed) => {
            let known = speed.valid().map(|speed| speed.0);
            let known = known.filter(|knots| (0.0..999.5).contains(knots));
            let figures = known.map_or_else(|| "___".to_owned(), |knots| format!("{knots:.0}"));
            ("GS", figures, "KT")
        }
        Datum::DesiredTrack(track) => ("DTK", degrees(track.valid().map(|track| track.0)), ""),
        Datum::Track(track) => ("TRK", degrees(track.valid().map(|track| track.0)), ""),
        Datum::TimeEnroute => ("ETE", "__:__".to_owned(), ""),
    }
}

#[cfg(test)]
mod tests;
