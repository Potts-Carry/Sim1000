// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The pages on which the crew sets the system up.
//!
//! Places and sizes are derived: measured in the first picture of 02177-03b#fig-1-14, scaled so that its title
//! and its softkeys lie where they do here, to about a unit. As there, what can be changed is cyan. What the
//! guide calls fixed is white here, though the figure has some of it in cyan.
//!
//! Not here yet: the boxes for the profiles of the crew, the alerts of the transition
//! altitude, of airspaces, of the arrival and of the runway, the altimeter for heights above a field, the scale
//! of the course and the airports that count as near. Their places are empty.

use avionics_base::calendar::Date;
use sim_glass::{Align, Canvas, FaceId, LayerId, Rect, Text, pt};
use sim1000_avionics::setup::{North, PositionFormat, TemperatureUnit, TimeFormat};
use sim1000_avionics::setup_page::{Cursor, Field, Part, SetupPage};

use super::named_box::{self, GROUND};
use super::utility;
use super::waypoint_page::written_variation;
use crate::colours::{BLACK, CYAN, LABEL, WHITE};
use crate::{clock, question};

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

const TIME: Box = Box {
    column: 0,
    ends: [202.1, 334.6],
    name: "Date / Time",
};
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

/// What draws the page, with its cursor.
struct Pen<'a, 'b> {
    canvas: &'a mut Canvas<'b>,
    cursor: Option<Cursor>,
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
        let (left, y) = (left_of(whole), line_of(whole, line));
        self.canvas.text(pt(left + LABEL_IN, y + 0.8), WORD, label);
        self.value([left + WIDE - VALUE_IN, y], value, field);
    }

    /// Draws a line with a number that is entered figure by figure. The figures of an entry take the places of
    /// those of the `number`, and the one at the cursor is dark on cyan.
    fn number(
        &mut self,
        whole: &Box,
        line: u8,
        label: &str,
        (number, unit, field): (&str, &str, Field),
    ) {
        let its = self.cursor.filter(|cursor| cursor.field == field);
        let Some((entry, is_dark)) = its.and_then(|its| Some((its.entry?, its.is_dark))) else {
            self.field(whole, line, label, (&[(number, unit)], field));
            return;
        };
        self.line(whole, line, label, (&[], None));
        let y = line_of(whole, line);
        let [large, small] = [VALUE, UNIT].map(|text| text.coloured(CYAN));
        let mut end = left_of(whole) + WIDE - VALUE_IN;
        self.canvas.text(pt(end, y), small.right(), unit);
        end -= self.canvas.width(small, unit);
        let mut letters: Vec<_> = entry.letters().map(|letter| (letter, false)).collect();
        if let Some((_, is_here)) = letters.get_mut(entry.place) {
            *is_here = !is_dark;
        }
        if field == Field::TimeOffset {
            letters.insert(letters.len().saturating_sub(2), (':', false));
        }
        for (letter, is_lit) in letters.into_iter().rev() {
            let letter = letter.to_string();
            let wide = self.canvas.width(large, &letter);
            if is_lit {
                let ground = Rect::new(end - wide, y - LIT / 2.0, wide, LIT);
                self.canvas.fill(ground, CYAN);
            }
            let colour = if is_lit { BLACK } else { CYAN };
            let style = large.right().coloured(colour);
            self.canvas.text(pt(end, y), style, &letter);
            end -= wide;
        }
    }

    /// Draws a value that ends at `x`.
    fn value(&mut self, [x, y]: [f32; 2], value: Value<'_>, field: Option<Field>) {
        let bright = self.cursor.filter(|cursor| !cursor.is_dark);
        let is_lit = field.is_some() && field == bright.map(|cursor| cursor.field);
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

/// The middle of the letters of the line of this number, from zero.
fn line_of(whole: &Box, line: u8) -> f32 {
    let [top, _] = whole.ends;
    top + FIRST + PITCH * f32::from(line)
}

/// Draws the page. Of the second one there is the ground alone.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &SetupPage) {
    canvas.layer(LayerId::Annunciation);
    canvas.fill(FIELD, GROUND);
    if shown.part == Part::Second {
        return;
    }
    let mut pen = Pen {
        canvas,
        cursor: shown.cursor,
    };
    time(&mut pen, shown);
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

/// Draws the box with the date and the time, with lines for what no receiver tells.
fn time(pen: &mut Pen<'_, '_>, shown: &SetupPage) {
    let time = shown.setup.time;
    pen.open(&TIME);
    let date = shown.moment.date.and_then(written_date);
    let date = date.as_deref().unwrap_or("__-___-__");
    pen.fixed(&TIME, 0, "Date", &[(date, "")]);
    let told = shown.moment.format;
    let clock = shown.moment.time_of_day;
    let clock = clock.map(|time| clock::written(time, told));
    let (figures, half) = clock.unwrap_or_else(|| ("__:__:__".to_owned(), ""));
    let clock = [(figures.as_str(), half), ("", clock::name(told))];
    pen.fixed(&TIME, 1, "Time", &clock);
    let format = match time.format {
        TimeFormat::LocalTwelve => "Local 12hr",
        TimeFormat::LocalTwentyFour => "Local 24hr",
        TimeFormat::Utc => "UTC",
    };
    pen.field(
        &TIME,
        2,
        "Time Format",
        (&[(format, "")], Field::TimeFormat),
    );
    if told == TimeFormat::Utc {
        pen.fixed(&TIME, 3, "Time Offset", &[("--:--", "")]);
        return;
    }
    let minutes = time.offset_min.unsigned_abs();
    let sign = if time.offset_min < 0 { '-' } else { '+' };
    let offset = format!("{sign}{:02}:{:02}", minutes / 60, minutes % 60);
    pen.number(&TIME, 3, "Time Offset", (&offset, "", Field::TimeOffset));
}

/// The day, the month and the year, as in the figure.
fn written_date(date: Date) -> Option<String> {
    const MONTHS: [&str; 12] = [
        "JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC",
    ];
    let month = MONTHS.get(usize::from(date.month).checked_sub(1)?)?;
    Some(format!(
        "{:02}-{month}-{:02}",
        date.day,
        date.year.rem_euclid(100)
    ))
}

fn units(pen: &mut Pen<'_, '_>, shown: &SetupPage) {
    let units = shown.setup.units;
    pen.open(&UNITS);
    let variation = written_variation(shown.moment.variation);
    let north: Value<'_> = match units.north {
        North::Magnetic => &[("Magnetic(°)", "")],
        North::True => &[("True(°", "T"), (")", "")],
    };
    pen.field(&UNITS, 0, "NAV Angle", (north, Field::Angle));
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
