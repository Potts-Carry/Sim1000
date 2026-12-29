// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The box at the top in the middle: the data bar, and under it the title of the page.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-5-3 and #fig-5-5, in which a pixel is a unit,
//! to about half a unit.

use std::time::Duration;

use sim_glass::{Align, Canvas, FaceId, LayerId, Rect, Text, pt};
use sim1000_avionics::data_bar::{Datum, Says};
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::procedure_loading;
use sim1000_avionics::setup::Units;

use crate::bar::{self, FOOT};
use crate::colours::{CYAN, LABEL, MAGENTA};
use crate::flight_display::{above_standard, across, distance};
use crate::screen::SCREEN;
use crate::{clock, direction, placed};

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
    for datum in shown.data {
        let (Datum { item, says }, colour) = placed::coloured(datum, MAGENTA);
        let [value, small] = [FIGURES, UNIT].map(|text| text.coloured(colour));
        let (figures, unit) = written(says, shown.units);
        canvas.text(pt(left, Y + 1.0), NAME, item.name());
        let runs = [(value, figures.as_str()), (small, unit)];
        canvas.runs(pt(left + FIGURES_FROM, Y), Align::Left, &runs);
        left += PITCH;
    }
    let loading = shown.loading().filter(|page| !page.is_viewed);
    if !shown.title.is_empty() || loading.is_some() {
        // The original has a longer dash, which the letters here do not have.
        let title = loading.map_or_else(
            || format!("{} - {}", shown.group.name(), shown.title),
            |page| procedure_loading::title(page.kind).to_owned(),
        );
        let at = pt(FIELD.centre().x, TITLE_Y);
        canvas.text_within(at, TITLE, FIELD.w - 20.0, &title);
    }
}

/// The figures of a field and their unit. In the place of figures that are not known there are lines.
pub(super) fn written(says: Says, units: Units) -> (String, &'static str) {
    let lines = |figures: Option<String>, lines: &str| figures.unwrap_or_else(|| lines.to_owned());
    match says {
        Says::Place(ident) => {
            let name = ident.map(|ident| ident.as_str().to_owned());
            (lines(name, "____"), "")
        }
        Says::Direction(degrees) => (direction::figures(degrees), direction::letter(units.north)),
        Says::Aside(degrees) => {
            let side = degrees.map_or("", |degrees| match degrees {
                0 => "",
                1.. => "R",
                _ => "L",
            });
            let figures = degrees.map(|degrees| format!("{}°", degrees.unsigned_abs()));
            (lines(figures, "___°"), side)
        }
        Says::Way(nm) => (lines(nm.and_then(distance), "__._"), "NM"),
        Says::Beside(nm) => (lines(nm.and_then(across), "_.__"), "NM"),
        Says::Speed(knots) => {
            let known = knots.filter(|knots| (0.0..999.5).contains(knots));
            (lines(known.map(|knots| format!("{knots:.0}")), "___"), "KT")
        }
        Says::Time(time) => (lines(time.map(hours_or_minutes), "__:__"), ""),
        Says::Clock(time, format) => {
            let (figures, half) = time.map_or_else(
                || ("__:__".to_owned(), ""),
                |time| clock::minutes(time, format),
            );
            (
                figures,
                if half.is_empty() {
                    clock::name(format)
                } else {
                    half
                },
            )
        }
        Says::Fuel(gallons) => {
            // As in the strip beside the page: no more than there is.
            let whole = gallons.map(|gallons| format!("{}", gallons.floor() as i64));
            (lines(whole, "___"), "GAL")
        }
        Says::Warmer(celsius) => {
            let (figures, letter) = above_standard(celsius, units.temperature);
            (lines(figures, "___°"), letter)
        }
        Says::Altitude => ("_____".to_owned(), "FT"),
        Says::Climb => ("_____".to_owned(), "FPM"),
    }
}

/// Hours and minutes, and below an hour minutes and seconds. The guide says so of the page for planning a trip,
/// 02177-03b#s5-7-trip-statistics; that it is the same here is assumed, and that nothing is rounded up.
fn hours_or_minutes(time: Duration) -> String {
    let seconds = time.as_secs();
    let (minutes, hours) = (seconds / 60, seconds / 3_600);
    if hours == 0 {
        format!("{minutes:02}:{:02}", seconds % 60)
    } else {
        format!("{hours:02}+{:02}", minutes % 60)
    }
}

#[cfg(test)]
mod tests;
