// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The pages on which the crew sets the system up.
//!
//! Places and sizes are derived: measured in the first picture of 02177-03b#fig-1-14, scaled so that its title
//! and its softkeys lie where they do here, to about a unit. As there, what can be changed is cyan. What the
//! guide calls fixed is white here, though the figure has some of it in cyan.
//!
//! Not here yet: the boxes for the profiles of the crew, the date and the time, the alerts of the transition
//! altitude, of airspaces, of the arrival and of the runway, the altimeter for heights above a field, the scale
//! of the course and the airports that count as near. Their places are empty.

use sim_glass::{Align, Canvas, FaceId, LayerId, Rect, Text, pt};
use sim1000_avionics::setup::{PositionFormat, TemperatureUnit};
use sim1000_avionics::setup_page::{Field, Part, SetupPage};

use super::named_box::{self, GROUND};
use super::utility;
use super::waypoint_page::written_variation;
use crate::colours::{BLACK, CYAN, LABEL, WHITE};
use crate::question;

/// The page.
pub(super) const FIELD: Rect = utility::FIELD;
/// Where something is asked. Its place is assumed.
pub(super) const ASKED: Rect = Rect::new(435.0, 330.0, 302.0, question::HIGH);

/// The left edges of the three columns of boxes, and how wide a box is.
const COLUMNS: [f32; 3] = [166.9, 451.3, 736.7];
const WIDE: f32 = 268.8;
/// From the left edge of a box to its name and to its labels, and from its right edge to the values.
const NAME_IN: f32 = 21.0;
const LABEL_IN: f32 = 8.3;
const VALUE_IN: f32 = 7.6;
/// From the upper edge of a box to its first line, and from one line to the next.
const FIRST: f32 = 23.4;
const PITCH: f32 = 29.9;
/// How high the ground of the cursor is.
const LIT: f32 = 20.0;

const WORD: Text = Text::new(FaceId::Regular, 11.5, LABEL).left();
const VALUE: Text = Text::new(FaceId::Regular, 13.5, WHITE);
const UNIT: Text = VALUE.sized(10.0);

/// A box: its column, its upper and its lower edge, and its name.
struct Box {
    column: usize,
    ends: [f32; 2],
    name: &'static str,
}

const UNITS: Box = Box {
    column: 0,
    ends: [357.4, 609.2],
    name: "Display Units",
};
const FLIGHT_DIRECTOR: Box = Box {
    column: 1,
    ends: [579.1, 621.3],
    name: "Flight Director",
};
const DATA_BAR: Box = Box {
    column: 2,
    ends: [202.1, 334.6],
    name: "MFD Data Bar Fields",
};
const COM: Box = Box {
    column: 2,
    ends: [452.0, 494.7],
    name: "COM Configuration",
};

/// What stands in a field: its words, and after each of them smaller letters.
type Value<'a> = &'a [(&'a str, &'a str)];

/// What draws the page, with the field under the cursor while that is bright.
struct Pen<'a, 'b> {
    canvas: &'a mut Canvas<'b>,
    lit: Option<Field>,
}

impl Pen<'_, '_> {
    /// Draws an empty box.
    fn open(&mut self, whole: &Box) {
        let left = left_of(whole);
        let [top, foot] = whole.ends;
        let edge = Rect::new(left, top, WIDE, foot - top);
        named_box::draw(self.canvas, whole.name, left + NAME_IN, edge);
    }

    /// Draws the line of this number, from zero, whose value is no field.
    fn fixed(&mut self, whole: &Box, line: u8, label: &str, value: Value<'_>) {
        self.line(whole, line, label, (value, None));
    }

    /// Draws a line whose value the crew can change.
    fn field(&mut self, whole: &Box, line: u8, label: &str, (value, field): (Value<'_>, Field)) {
        self.line(whole, line, label, (value, Some(field)));
    }

    fn line(
        &mut self,
        whole: &Box,
        line: u8,
        label: &str,
        (value, field): (Value<'_>, Option<Field>),
    ) {
        let left = left_of(whole);
        let [top, _] = whole.ends;
        let y = top + FIRST + PITCH * f32::from(line);
        self.canvas.text(pt(left + LABEL_IN, y + 0.8), WORD, label);
        self.value([left + WIDE - VALUE_IN, y], value, field);
    }

    /// Draws a value that ends at `x`.
    fn value(&mut self, [x, y]: [f32; 2], value: Value<'_>, field: Option<Field>) {
        let is_lit = field.is_some() && field == self.lit;
        if is_lit {
            let widths = value.iter().map(|(word, small)| {
                self.canvas.width(VALUE, word) + self.canvas.width(UNIT, small)
            });
            let wide = widths.sum::<f32>() + 5.0;
            let ground = Rect::new(x + 2.5 - wide, y - LIT / 2.0, wide, LIT);
            self.canvas.fill(ground, CYAN);
        }
        let colour = match field {
            _ if is_lit => BLACK,
            Some(_) => CYAN,
            None => WHITE,
        };
        let [large, small] = [VALUE, UNIT].map(|text| text.coloured(colour));
        let pairs = value.iter();
        let runs: Vec<_> = pairs
            .flat_map(|(word, unit)| [(large, *word), (small, *unit)])
            .collect();
        self.canvas.runs(pt(x, y), Align::Right, &runs);
    }
}

fn left_of(whole: &Box) -> f32 {
    COLUMNS.get(whole.column).copied().unwrap_or_default()
}

/// Draws the page. Of the second one there is the ground alone.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &SetupPage) {
    canvas.layer(LayerId::Annunciation);
    canvas.fill(FIELD, GROUND);
    if shown.part == Part::Second {
        return;
    }
    let cursor = shown.cursor.filter(|cursor| !cursor.is_dark);
    let mut pen = Pen {
        canvas,
        lit: cursor.map(|cursor| cursor.field),
    };
    units(&mut pen, shown);
    pen.open(&FLIGHT_DIRECTOR);
    pen.fixed(&FLIGHT_DIRECTOR, 0, "Format Active", &[("Single Cue", "")]);
    pen.open(&DATA_BAR);
    // They are those that the bar at the top always has.
    let fields = [
        ("Field 1", "GS"),
        ("Field 2", "DTK"),
        ("Field 3", "TRK"),
        ("Field 4", "ETE"),
    ];
    for (line, (label, name)) in (0..).zip(fields) {
        pen.fixed(&DATA_BAR, line, label, &[(name, "")]);
    }
    pen.open(&COM);
    pen.fixed(&COM, 0, "Channel Spacing", &[("25.0 kHz", "")]);
}

fn units(pen: &mut Pen<'_, '_>, shown: &SetupPage) {
    let units = shown.setup.units;
    pen.open(&UNITS);
    let variation = written_variation(shown.variation);
    pen.fixed(&UNITS, 0, "NAV Angle", &[("Magnetic(°)", "")]);
    pen.fixed(&UNITS, 1, "MAG VAR", &[(&variation, "")]);
    pen.fixed(&UNITS, 2, "DIS, SPD", &[("Nautical(", "NM,KT"), (")", "")]);
    pen.fixed(&UNITS, 3, "ALT, VS", &[("Feet(", "FT,FPM"), (")", "")]);
    let temperature: Value<'_> = match units.temperature {
        TemperatureUnit::Celsius => &[("Celsius(", "°C"), (")", "")],
        TemperatureUnit::Fahrenheit => &[("Fahrenheit(", "°F"), (")", "")],
    };
    pen.field(&UNITS, 4, "Temperature", (temperature, Field::Temperature));
    let fuel = [("Gallons(", "GAL,GAL/HR"), (")", "")];
    pen.fixed(&UNITS, 5, "Fuel", &fuel);
    pen.fixed(&UNITS, 6, "Weight", &[("Pounds(", "LB"), (")", "")]);
    let position = match units.position {
        PositionFormat::Minutes => "HDDD°MM.MM'",
        PositionFormat::Seconds => "HDDD°MM'SS.S\"",
    };
    pen.field(&UNITS, 7, "Position", (&[(position, "")], Field::Position));
}

/// The two lines of the question whether to go back to what was set at first.
pub(super) const fn words(shown: &SetupPage) -> [&'static str; 2] {
    let setup = match shown.part {
        Part::First => "Restore Setup 1",
        Part::Second => "Restore Setup 2",
    };
    [setup, "Page Defaults?"]
}

#[cfg(test)]
mod tests;
