// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The pages on which the crew sets the system up.
//!
//! Places and sizes are derived: measured in the first picture of 02177-03b#fig-1-14, scaled so that its title
//! and its softkeys lie where they do here, to about a unit. As there, what can be changed is cyan. What the
//! guide calls fixed is white here, though the figure has some of it in cyan.
//!
//! Not here yet: the boxes for the alerts of airspaces and of the runway, and those of the second page. Their places
//! are empty.

use avionics_base::calendar::Date;
use avionics_base::navdata::WantedSurface;
use sim_glass::{Canvas, LayerId, Rect};
use sim1000_avionics::data_bar::Item;
use sim1000_avionics::setup::{
    ArrivalAlert, DataBar, NearAirports, North, PositionFormat, Qfe, QfeReference, ScaleChoice,
    TemperatureUnit, TimeFormat, Transition,
};
use sim1000_avionics::setup_page::{Field, Part, SetupPage};

use super::named_box::GROUND;
use super::utility;
use super::waypoint_page::written_variation;
use crate::{clock, question};

mod list;
mod pen;
mod profiles;

pub(super) use list::{draw as draw_list, field as list_field};
use pen::{Box, Pen, Value};
pub(super) use profiles::{draw_window, window_field};

/// The page.
pub(super) const FIELD: Rect = utility::FIELD;
/// Where something is asked. Its place is assumed.
pub(super) const ASKED: Rect = Rect::new(435.0, 330.0, 302.0, question::HIGH);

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
const TRANSITION: Box = Box {
    column: 0,
    ends: [632.0, 703.8],
    name: "BARO Transition Alert",
};
const ARRIVAL: Box = Box {
    column: 1,
    ends: [447.1, 489.3],
    name: "Arrival Alert",
};
const FLIGHT_DIRECTOR: Box = Box {
    column: 1,
    ends: [579.1, 621.3],
    name: "Flight Director",
};
const QFE: Box = Box {
    column: 1,
    ends: [644.1, 714.9],
    name: "BARO QFE",
};
const DATA_BAR: Box = Box {
    column: 2,
    ends: [202.1, 334.6],
    name: "MFD Data Bar Fields",
};
const COURSE: Box = Box {
    column: 2,
    ends: [357.4, 429.2],
    name: "GPS CDI",
};
const COM: Box = Box {
    column: 2,
    ends: [452.0, 494.7],
    name: "COM Configuration",
};
const NEAREST: Box = Box {
    column: 2,
    ends: [516.4, 588.2],
    name: "Nearest Airport",
};

/// Draws the page. Both have the box with the profiles, and of the second one there is no more.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &SetupPage) {
    canvas.layer(LayerId::Annunciation);
    canvas.fill(FIELD, GROUND);
    // While there is a window the cursor is in that.
    let cursor = shown.cursor.filter(|_| shown.profiles.window.is_none());
    let mut pen = Pen::new(canvas, cursor);
    profiles::draw(&mut pen, &shown.profiles);
    if shown.part == Part::Second {
        return;
    }
    time(&mut pen, shown);
    units(&mut pen, shown);
    transition(&mut pen, shown.setup.transition);
    arrival(&mut pen, shown.setup.arrival);
    pen.open(&FLIGHT_DIRECTOR);
    pen.fixed(
        FLIGHT_DIRECTOR.line(0),
        "Format Active",
        &[("Single Cue", "")],
    );
    qfe(&mut pen, shown.setup.qfe);
    pen.open(&DATA_BAR);
    let DataBar(items) = shown.setup.data_bar;
    let fields = Field::OF_THE_BAR.into_iter().zip(items.map(Item::name));
    for (number, (field, name)) in (0..).zip(fields) {
        let label = format!("Field {}", number + 1);
        pen.field(DATA_BAR.line(number), &label, (&[(name, "")], field));
    }
    course(&mut pen, shown);
    pen.open(&COM);
    pen.fixed(COM.line(0), "Channel Spacing", &[("25.0 kHz", "")]);
    near_airports(&mut pen, shown.setup.near_airports);
}

/// Draws the box with the date and the time, with lines for what no receiver tells.
fn time(pen: &mut Pen<'_, '_>, shown: &SetupPage) {
    let time = shown.setup.time;
    pen.open(&TIME);
    let date = shown.moment.date.and_then(written_date);
    let date = date.as_deref().unwrap_or("__-___-__");
    pen.fixed(TIME.line(0), "Date", &[(date, "")]);
    let told = shown.moment.format;
    let clock = shown.moment.time_of_day;
    let clock = clock.map(|time| clock::written(time, told));
    let (figures, half) = clock.unwrap_or_else(|| ("__:__:__".to_owned(), ""));
    let clock = [(figures.as_str(), half), ("", clock::name(told))];
    pen.fixed(TIME.line(1), "Time", &clock);
    let format = match time.format {
        TimeFormat::LocalTwelve => "Local 12hr",
        TimeFormat::LocalTwentyFour => "Local 24hr",
        TimeFormat::Utc => "UTC",
    };
    pen.field(
        TIME.line(2),
        "Time Format",
        (&[(format, "")], Field::TimeFormat),
    );
    if told == TimeFormat::Utc {
        pen.fixed(TIME.line(3), "Time Offset", &[("--:--", "")]);
        return;
    }
    let minutes = time.offset_min.unsigned_abs();
    let sign = if time.offset_min < 0 { '-' } else { '+' };
    let offset = format!("{sign}{:02}:{:02}", minutes / 60, minutes % 60);
    pen.number(
        TIME.line(3),
        "Time Offset",
        (&offset, "", Field::TimeOffset),
    );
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
    pen.field(UNITS.line(0), "NAV Angle", (north, Field::Angle));
    pen.fixed(UNITS.line(1), "MAG VAR", &[(&variation, "")]);
    pen.fixed(
        UNITS.line(2),
        "DIS, SPD",
        &[("Nautical(", "NM,KT"), (")", "")],
    );
    pen.fixed(UNITS.line(3), "ALT, VS", &[("Feet(", "FT,FPM"), (")", "")]);
    let temperature: Value<'_> = match units.temperature {
        TemperatureUnit::Celsius => &[("Celsius(", "°C"), (")", "")],
        TemperatureUnit::Fahrenheit => &[("Fahrenheit(", "°F"), (")", "")],
    };
    pen.field(
        UNITS.line(4),
        "Temperature",
        (temperature, Field::Temperature),
    );
    let fuel = [("Gallons(", "GAL,GAL/HR"), (")", "")];
    pen.fixed(UNITS.line(5), "Fuel", &fuel);
    pen.fixed(UNITS.line(6), "Weight", &[("Pounds(", "LB"), (")", "")]);
    let position = match units.position {
        PositionFormat::Minutes => "HDDD°MM.MM'",
        PositionFormat::Seconds => "HDDD°MM'SS.S\"",
    };
    pen.field(
        UNITS.line(7),
        "Position",
        (&[(position, "")], Field::Position),
    );
}

/// Draws the box with the places where the altimeter setting flashes.
fn transition(pen: &mut Pen<'_, '_>, shown: Transition) {
    let Transition { altitude, level } = shown;
    pen.open(&TRANSITION);
    let line = TRANSITION.beside_switch(0);
    pen.switch(line, altitude.is_on, Field::AltitudeAlert);
    let feet = altitude.at.to_string();
    pen.number(line, "Altitude", (&feet, "FT", Field::TransitionAltitude));
    let line = TRANSITION.beside_switch(1);
    pen.switch(line, level.is_on, Field::LevelAlert);
    let hundreds = format!("FL{:03}", level.at);
    pen.number(line, "Level", (&hundreds, "", Field::TransitionLevel));
}

/// Draws the box with the alert of the arrival.
fn arrival(pen: &mut Pen<'_, '_>, shown: ArrivalAlert) {
    pen.open(&ARRIVAL);
    let line = ARRIVAL.beside_switch(0);
    pen.switch(line, shown.is_on, Field::ArrivalAlert);
    let distance = format!("{:.1}", shown.distance_nm());
    pen.number(line, "Distance", (&distance, "NM", Field::ArrivalDistance));
}

/// Draws the box with the scale of the course from the satellites: what may be, and what is.
fn course(pen: &mut Pen<'_, '_>, shown: &SetupPage) {
    pen.open(&COURSE);
    let chosen = match shown.setup.scale {
        ScaleChoice::Automatic => &[("Auto", "")],
        ScaleChoice::Two => &[("2.00", "NM")],
        ScaleChoice::One => &[("1.00", "NM")],
        ScaleChoice::ThreeTenths => &[("0.30", "NM")],
    };
    pen.field(COURSE.line(0), "Format Allowed", (chosen, Field::Scale));
    let now = shown.moment.scale_nm;
    let now = now.map_or_else(|| "_.__".to_owned(), |nm| format!("{nm:.2}"));
    pen.fixed(COURSE.line(1), "System CDI", &[(&now, "NM")]);
}

/// Draws the box that says which airports are among the nearest.
fn near_airports(pen: &mut Pen<'_, '_>, shown: NearAirports) {
    pen.open(&NEAREST);
    let surface = match shown.surface {
        WantedSurface::Any => "Any",
        WantedSurface::HardOnly => "Hard Only",
        WantedSurface::HardOrSoft => "Hard/Soft",
        WantedSurface::WaterOnly => "Water",
    };
    let line = NEAREST.line(0);
    pen.field(line, "Runway Surface", (&[(surface, "")], Field::Surface));
    let feet = shown.runway_ft.to_string();
    let length = (feet.as_str(), "FT", Field::RunwayLength);
    pen.number(NEAREST.line(1), "Minimum Length", length);
}

/// Draws the box with the reference point for heights above a field.
fn qfe(pen: &mut Pen<'_, '_>, shown: Qfe) {
    pen.open(&QFE);
    let [reference, elevation] = QFE.halves(0);
    let its = match shown.reference {
        QfeReference::Manual => "Manual",
        QfeReference::Origin => "FMS ORIG",
        QfeReference::Destination => "FMS DEST",
    };
    pen.field(reference, "REF", (&[(its, "")], Field::QfeReference));
    let feet = shown.elevation_ft.map(|feet| feet.to_string());
    let feet = feet.as_deref().unwrap_or("____");
    if shown.reference == QfeReference::Manual {
        pen.number(elevation, "ELEV", (feet, "FT", Field::QfeElevation));
    } else {
        pen.fixed(elevation, "ELEV", &[(feet, "FT")]);
    }
    let line = QFE.beside_switch(1);
    if shown.elevation_ft.is_some() {
        pen.switch(line, shown.is_on, Field::Qfe);
    } else {
        pen.no_switch(line);
    }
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
