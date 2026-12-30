// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page that works out a trip.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-5-80, scaled so that its title and its softkeys lie where
//! they do here, to about a unit. As there, what the crew can change is cyan. That what the sensors say is white is
//! assumed, as is every number of dashes that the figure does not show.
//!
//! Not here yet: the line with the safe altitude.

use core::time::Duration;

use avionics_base::readings::{AltimeterSetting, PressureUnit};
use sim_glass::{Align, Canvas, FaceId, LayerId, Rect, Rgba8, Text, pt};
use sim1000_avionics::map::Layers;
use sim1000_avionics::setup::{TemperatureUnit, TimeFormat, Units};
use sim1000_avionics::trip_page::{Cursor, End, Entry, Field, Legs, Mode, OtherStats, TripPage};

use super::named_box::{self, GROUND};
use super::utility;
use crate::box_edge;
use crate::colours::{AMBER, BLACK, CYAN, IDLE, LABEL, WHITE};
use crate::flight_display::distance;
use crate::{clock, direction, entry, map};

/// The page.
pub(super) const FIELD: Rect = utility::FIELD;

/// The boxes, and where the name of each begins.
const INPUT: (Rect, f32) = (Rect::new(173.4, 76.1, 822.9, 315.1), 196.5);
const TRIP: (Rect, f32) = (Rect::new(173.4, 415.4, 258.1, 285.1), 196.5);
const FUEL: (Rect, f32) = (Rect::new(456.1, 415.4, 258.2, 285.1), 480.0);
const OTHER: (Rect, f32) = (Rect::new(739.7, 415.4, 256.6, 285.1), 763.6);
/// Where the small map belongs.
const MAP: Rect = Rect::new(182.6, 93.4, 255.8, 283.5);

/// The line with the mode: where its label begins, where the mode does, and the rule below it.
const MODE_X: [f32; 2] = [629.4, 740.4];
const MODE_Y: f32 = 99.5;
const MODE_RULE: [f32; 3] = [466.0, 988.5, 112.6];
/// The rule below the way, and the one between the two columns, whose third number is where it stands.
const WAY_RULE: [f32; 3] = [466.0, 706.6, 185.8];
const COLUMN_RULE: [f32; 3] = [122.6, 376.9, 727.3];

/// The line with the plan: the two labels and what stands behind them.
const PLAN_Y: f32 = 129.2;
const PLAN_X: [f32; 2] = [466.0, 513.9];
const LEGS_X: [f32; 2] = [584.8, 620.3];
/// The names of the two waypoints. The arrow between them has its foot and its head here, and barbs that reach so
/// far back and to each side.
const WAY_Y: f32 = 158.9;
const WAY_X: [f32; 2] = [466.0, 611.0];
const ARROW: [f32; 2] = [578.0, 592.0];
const BARB: f32 = 3.8;
/// The room of a letter of a name that is being entered.
const ROOM: [f32; 2] = [13.5, LIT];

/// The columns: where a label begins, where its value ends, and the first line. The next is one pitch below.
const LEFT: Column = Column::new(466.0, 705.8, 219.9);
const RIGHT: Column = Column::new(748.2, 987.8, 130.4);
const TRIP_LINES: Column = Column::new(181.8, 424.5, 439.3);
const FUEL_LINES: Column = Column::new(465.4, 705.8, 439.3);
const OTHER_LINES: Column = Column::new(747.4, 987.8, 439.3);
const PITCH: f32 = 30.0;
/// How high the ground of the cursor is.
const LIT: f32 = 21.0;

const WORD: Text = Text::new(FaceId::Regular, 11.5, LABEL).left();
const VALUE: Text = Text::new(FaceId::Regular, 13.5, WHITE);
const UNIT: Text = VALUE.sized(10.5);

/// Lines of labels with their values.
#[derive(Clone, Copy)]
struct Column {
    label: f32,
    end: f32,
    first: f32,
}

impl Column {
    const fn new(label: f32, end: f32, first: f32) -> Self {
        Self { label, end, first }
    }

    fn y(self, line: usize) -> f32 {
        self.first + PITCH * line as f32
    }
}

/// What stands behind a label: the figures and the unit.
type Value = (String, &'static str);

/// Draws the page.
pub(super) fn draw(canvas: &mut Canvas<'_>, page: &TripPage, units: Units, layers: &Layers) {
    canvas.layer(LayerId::Annunciation);
    canvas.fill(FIELD, GROUND);
    for ((edge, x), name) in [
        (INPUT, "Input Data"),
        (TRIP, "Trip Stats"),
        (FUEL, "Fuel Stats"),
        (OTHER, "Other Stats"),
    ] {
        named_box::draw(canvas, name, x, edge);
    }
    box_edge::draw(canvas, MAP, 0.0, 1.0);
    map::mini::draw_trip(canvas, MAP, page, layers);
    let [label, mode] = MODE_X.map(|x| pt(x, MODE_Y));
    canvas.text(label, WORD, "Page Mode  -");
    canvas.text(mode, VALUE.left(), page.mode.name());
    for [from, to, y] in [MODE_RULE, WAY_RULE] {
        canvas.line(pt(from, y), pt(to, y), 1.5, LABEL);
    }
    let [from, to, x] = COLUMN_RULE;
    canvas.line(pt(x, from), pt(x, to), 1.5, LABEL);
    way(canvas, page);
    inputs(canvas, page, units.temperature);
    let north = direction::letter(units.north);
    stats(canvas, TRIP_LINES, of_trip(page, north));
    stats(canvas, FUEL_LINES, of_fuel(page));
    stats(canvas, OTHER_LINES, of_the_air(&page.other));
}

/// The colour of a figure that goes by these.
fn by(is_reckoned: bool) -> Rgba8 {
    if is_reckoned { AMBER } else { WHITE }
}

/// Draws the plan with its legs, and the ends of the way. What the crew chooses with is cyan: the plan, or the ends.
/// The plan is grey while the way goes by the ends: 02177-03b#fig-5-82.
fn way(canvas: &mut Canvas<'_>, page: &TripPage) {
    let shown = [
        (PLAN_X, "FPL", Field::Plan, format!("{:02}", page.plan)),
        (LEGS_X, "LEG", Field::Legs, legs(page.plan, page.legs)),
    ];
    for ([label, value], name, field, words) in shown {
        let [label, at] = [label, value].map(|x| pt(x, PLAN_Y));
        if page.is_by_waypoints {
            canvas.text(label, WORD.coloured(IDLE), name);
            canvas.text(at, VALUE.left().coloured(IDLE), &words);
        } else {
            canvas.text(label, WORD, name);
            let wide = canvas.width(VALUE, &words) + 2.0;
            let lit = lit(page.cursor, field, [value, PLAN_Y], wide);
            entry::draw_whole(canvas, [value, PLAN_Y], VALUE, &words, lit);
        }
    }
    arrow(canvas);
    let ends = page.ends.into_iter().zip([Field::From, Field::To]);
    for (x, (end, field)) in WAY_X.into_iter().zip(ends) {
        let name = match &end {
            End::Unknown => "",
            End::Here => "P.POS",
            End::Waypoint(ident) => ident,
        };
        if !page.is_by_waypoints {
            let name = if name.is_empty() { "______" } else { name };
            canvas.text(pt(x, WAY_Y), VALUE.left(), name);
            continue;
        }
        let its = page.cursor.filter(|cursor| cursor.field == field);
        if let Some(Cursor {
            entry: Entry::Name(name),
            is_dark,
            ..
        }) = its
        {
            entry::draw(canvas, [x, WAY_Y], (VALUE, ROOM), name, is_dark);
        } else {
            let lit = lit(page.cursor, field, [x, WAY_Y], 6.0 * ROOM[0]);
            entry::draw_whole(canvas, [x, WAY_Y], VALUE, name, lit);
        }
    }
}

/// The arrow from the one end to the other.
fn arrow(canvas: &mut Canvas<'_>) {
    let [from, to] = ARROW;
    let head = pt(to, WAY_Y);
    canvas.line(pt(from, WAY_Y), head, 1.5, WHITE);
    for side in [-1.0, 1.0] {
        let end = pt(to - BARB, WAY_Y + side * BARB);
        canvas.line(end, head, 1.5, WHITE);
    }
}

/// Which legs the figures are for: the whole of a stored plan, and of the active one what is left.
fn legs(plan: usize, legs: Legs) -> String {
    match legs {
        Legs::All if plan == 0 => "REM".to_owned(),
        Legs::All => "CUM".to_owned(),
        Legs::Leg(number) => format!("{number:02}"),
    }
}

fn is_lit(cursor: Option<Cursor>, field: Field) -> bool {
    cursor.is_some_and(|cursor| cursor.field == field && !cursor.is_dark)
}

/// The ground of the cursor behind words that begin here, while it is on this field and bright.
fn lit(cursor: Option<Cursor>, field: Field, [x, y]: [f32; 2], wide: f32) -> Option<Rect> {
    is_lit(cursor, field).then(|| Rect::new(x - 1.0, y - LIT / 2.0, wide, LIT))
}

/// Draws what goes in.
fn inputs(canvas: &mut Canvas<'_>, page: &TripPage, unit: TemperatureUnit) {
    let its = &page.inputs;
    let (format, pressure) = page.told_in;
    let departure = time(page.departure, format);
    let speed = whole(its.ground_speed, 3, "KT");
    let flow = number(its.fuel_flow, 1, "___._", "GAL/HR");
    let setting = page.setting.map(|setting| match setting {
        AltimeterSetting::InchesOfMercury { hundredths } => (
            format!("{}.{:02}", hundredths / 100, hundredths % 100),
            "IN",
        ),
        AltimeterSetting::Hectopascals { whole } => (whole.to_string(), "HPA"),
        AltimeterSetting::Standard => ("STD".to_owned(), ""),
    });
    let setting = setting.unwrap_or_else(|| match pressure {
        PressureUnit::Inches => ("__.__".to_owned(), "IN"),
        PressureUnit::Hectopascals => ("____".to_owned(), "HPA"),
    });
    let degrees = its.temperature.map(|celsius| unit.of(celsius));
    let letter = match unit {
        TemperatureUnit::Celsius => "C",
        TemperatureUnit::Fahrenheit => "F",
    };
    let temperature = number(degrees, 0, "___", letter);
    let temperature = (format!("{}\u{b0}", temperature.0), letter);
    let lines = [
        (LEFT, 0, "Departure Time", Field::Departure, departure),
        (LEFT, 1, "Ground Speed", Field::GroundSpeed, speed),
        (LEFT, 2, "Fuel Flow", Field::FuelFlow, flow),
        (
            LEFT,
            3,
            "Fuel on Board",
            Field::Fuel,
            whole(its.fuel, 3, "GAL"),
        ),
        (
            RIGHT,
            0,
            "Calibrated Airspeed",
            Field::Airspeed,
            whole(its.airspeed, 3, "KT"),
        ),
        (
            RIGHT,
            1,
            "Indicated Altitude",
            Field::Altitude,
            whole(its.altitude, 5, "FT"),
        ),
        (RIGHT, 2, "Barometric Pressure", Field::Setting, setting),
        (
            RIGHT,
            3,
            "Total Air Temperature",
            Field::Temperature,
            temperature,
        ),
    ];
    for (column, line, label, field, value) in lines {
        let y = column.y(line);
        canvas.text(pt(column.label, y + 0.8), WORD, label);
        input(canvas, page, [column.end, y], field, value);
    }
}

/// Draws a value that goes in, or what the crew enters in its place.
fn input(
    canvas: &mut Canvas<'_>,
    page: &TripPage,
    [end, y]: [f32; 2],
    field: Field,
    (figures, unit): Value,
) {
    let colour = match page.mode {
        Mode::Manual => CYAN,
        Mode::Automatic if field == Field::GroundSpeed && page.is_speed_reckoned => AMBER,
        Mode::Automatic => WHITE,
    };
    let its = page.cursor.filter(|cursor| cursor.field == field);
    if let Some(Cursor {
        entry: Entry::Number(entry),
        is_dark,
        ..
    }) = its
    {
        // The figures are those of the whole day, whatever half of it stood there.
        let unit = if field == Field::Departure {
            clock::name(page.told_in.0)
        } else {
            unit
        };
        canvas.text(pt(end, y), UNIT.right().coloured(CYAN), unit);
        let mut end = end - canvas.width(UNIT, unit);
        if field == Field::Temperature {
            let style = VALUE.right().coloured(CYAN);
            canvas.text(pt(end, y), style, "\u{b0}");
            end -= canvas.width(VALUE, "\u{b0}");
        }
        // What stands among the figures and is not entered.
        let sign = match (field, page.told_in.1) {
            (Field::Departure, _) => Some((':', 2)),
            (Field::FuelFlow, _) => Some(('.', 1)),
            (Field::Setting, PressureUnit::Inches) => Some(('.', 2)),
            _ => None,
        };
        entry::draw_number(canvas, [end, y], (VALUE, LIT), (&entry, is_dark), sign);
        return;
    }
    let is_lit = is_lit(page.cursor, field);
    if is_lit {
        let wide = canvas.width(VALUE, &figures) + canvas.width(UNIT, unit) + 4.0;
        canvas.fill(Rect::new(end + 2.0 - wide, y - LIT / 2.0, wide, LIT), CYAN);
    }
    value(
        canvas,
        [end, y],
        (&figures, unit),
        if is_lit { BLACK } else { colour },
    );
}

fn value(
    canvas: &mut Canvas<'_>,
    [end, y]: [f32; 2],
    (figures, unit): (&str, &str),
    colour: Rgba8,
) {
    let runs = [
        (VALUE.coloured(colour), figures),
        (UNIT.coloured(colour), unit),
    ];
    canvas.runs(pt(end, y), Align::Right, &runs);
}

/// What the page has worked out: its label, its value and its colour.
type Line = (&'static str, Value, Rgba8);

/// Draws lines of what the page has worked out. Those without a label stay empty.
fn stats<const N: usize>(canvas: &mut Canvas<'_>, column: Column, lines: [Line; N]) {
    for (line, (label, (figures, unit), colour)) in lines.into_iter().enumerate() {
        let y = column.y(line);
        canvas.text(pt(column.label, y + 0.8), WORD, label);
        value(canvas, [column.end, y], (&figures, unit), colour);
    }
}

fn of_trip(page: &TripPage, north: &'static str) -> [Line; 7] {
    let (trip, format) = (&page.trip, page.told_in.0);
    let way = by(page.is_way_reckoned);
    // As in the list of the flight plan: 02177-03b#s5-8-dead-reckoning.
    let course = by(page.is_way_reckoned && page.is_by_waypoints);
    let hour = by(page.is_way_reckoned || page.is_speed_reckoned);
    let distance = trip.distance.and_then(distance);
    let [rises, sets] = trip.sun;
    [
        (
            "Desired Track",
            (direction::figures(trip.track), north),
            course,
        ),
        (
            "Distance",
            (distance.unwrap_or_else(|| "____".to_owned()), "NM"),
            way,
        ),
        ("ETE", (enroute(trip.enroute), ""), hour),
        ("ETA", time(trip.arrival, format), hour),
        ("", (String::new(), ""), WHITE),
        ("Sunrise", time(rises, format), hour),
        ("Sunset", time(sets, format), hour),
    ]
}

fn of_fuel(page: &TripPage) -> [Line; 6] {
    let fuel = &page.fuel;
    let speed = by(page.is_speed_reckoned);
    let end = by(page.is_way_reckoned || page.is_speed_reckoned);
    let efficiency = number(fuel.efficiency, 3, "__.___", "NM/GAL");
    let remaining = whole(fuel.remaining, 3, "GAL");
    let lasts = (hours(fuel.remaining_endurance), "");
    let required = number(fuel.required, 1, "___._", "GAL");
    [
        ("Efficiency", efficiency, speed),
        // How long the fuel lasts depends on no place and no speed.
        ("Total Endurance", (hours(fuel.endurance), ""), WHITE),
        ("Remaining Fuel", remaining, end),
        ("Remaining Endurance", lasts, end),
        ("Fuel Required", required, end),
        ("Total Range", whole(fuel.range, 4, "NM"), speed),
    ]
}

fn of_the_air(air: &OtherStats) -> [Line; 2] {
    let altitude = whole(air.density_altitude, 6, "FT");
    [
        ("Density Altitude", altitude, WHITE),
        ("True Airspeed", whole(air.airspeed, 3, "KT"), WHITE),
    ]
}

/// A number with so many places behind the point, or its dashes.
fn number(value: Option<f64>, places: usize, dashes: &str, unit: &'static str) -> Value {
    let told = |value: f64| {
        let figures = format!("{value:.places$}");
        // Nothing is not less than nothing.
        match figures.strip_prefix('-') {
            Some(nothing) if nothing.bytes().all(|byte| b"0.".contains(&byte)) => {
                nothing.to_owned()
            }
            _ => figures,
        }
    };
    let figures = value.map_or_else(|| dashes.to_owned(), told);
    (figures, unit)
}

/// A whole number, or so many dashes.
fn whole(value: Option<f64>, dashes: usize, unit: &'static str) -> Value {
    let figures = value.map_or_else(
        || "_".repeat(dashes),
        |value| (value.round() as i64).to_string(),
    );
    (figures, unit)
}

/// A time of day, with the half of it or with whose time it is.
fn time(of_day: Option<Duration>, format: TimeFormat) -> Value {
    match of_day.map(|time| clock::minutes(time, format)) {
        Some((figures, "")) => (figures, clock::name(format)),
        Some(told) => told,
        None => ("__:__".to_owned(), clock::name(format)),
    }
}

/// Hours and minutes, of which those that have only begun do not count.
fn hours(time: Option<Duration>) -> String {
    time.map_or_else(
        || "_+__".to_owned(),
        |time| {
            let minutes = time.as_secs() / 60;
            format!("{}+{:02}", minutes / 60, minutes % 60)
        },
    )
}

/// The same, and minutes and seconds of what is less than an hour.
pub(super) fn enroute(time: Option<Duration>) -> String {
    match time.map(|time| time.as_secs()) {
        Some(seconds) if seconds < 3_600 => format!("{:02}:{:02}", seconds / 60, seconds % 60),
        _ => hours(time),
    }
}

#[cfg(test)]
mod tests;
