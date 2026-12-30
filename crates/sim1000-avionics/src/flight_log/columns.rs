// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The columns of the log: what 02177-03b#s8-8 lists, in its order. Their names and how many digits a figure has are
//! assumed.

use core::fmt;
use core::time::Duration;

use avionics_base::calendar::Date;
use avionics_base::memory::Ident;
use avionics_base::readings::{AltimeterSetting, PressureUnit, Quantity, Reading, UnitKind};

use super::Plain;
use super::moment::Moment;
use crate::navigation_source::Source;
use crate::radios::Which;

/// What stands in a cell.
pub(super) enum Cell {
    /// Nobody knows it.
    Empty,
    /// A number with so many digits behind the point.
    Number(f64, usize),
    Word(&'static str),
    Name(Ident),
    Date(Date),
    /// Since midnight.
    Time(Duration),
}

impl Cell {
    pub(super) fn number(value: Option<f64>, places: usize) -> Self {
        let value = value.filter(|value| value.is_finite());
        value.map_or(Self::Empty, |value| Self::Number(value, places))
    }

    fn of<Q: Quantity>(reading: Reading<Q>, places: usize) -> Self {
        Self::number(reading.valid().map(|value| value.value()), places)
    }

    fn gauge(value: Option<f32>, places: usize) -> Self {
        Self::number(value.map(f64::from), places)
    }
}

impl fmt::Display for Cell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => Ok(()),
            Self::Number(value, places) => write!(f, "{value:.places$}"),
            Self::Word(word) => f.write_str(word),
            Self::Name(name) => Plain(name).fmt(f),
            Self::Date(Date { year, month, day }) => write!(f, "{year:04}-{month:02}-{day:02}"),
            Self::Time(time) => {
                let seconds = time.as_secs();
                let (hour, minute) = (seconds / 3_600, seconds / 60 % 60);
                write!(f, "{hour:02}:{minute:02}:{:02}", seconds % 60)
            }
        }
    }
}

/// One of them.
pub(super) struct Column {
    pub(super) name: &'static str,
    /// Empty: it has none.
    pub(super) unit: &'static str,
    pub(super) of: fn(&Moment<'_>) -> Cell,
}

const fn column(name: &'static str, unit: &'static str, of: fn(&Moment<'_>) -> Cell) -> Column {
    Column { name, unit, of }
}

/// What no unit tells the deck.
const fn untold(_: &Moment<'_>) -> Cell {
    Cell::Empty
}

pub(super) const COLUMNS: &[Column] = &[
    column("Local Date", "", |its| {
        its.local.date.map_or(Cell::Empty, Cell::Date)
    }),
    column("Local Time", "", |its| {
        its.local.time.map_or(Cell::Empty, Cell::Time)
    }),
    column("GPS Altitude MSL", "ft", |its| {
        Cell::of(its.position.height_above_sea, 1)
    }),
    column("GPS Altitude WGS84", "ft", untold),
    column("Baro Altitude", "ft", |its| {
        Cell::of(its.counted.instruments.altitude, 1)
    }),
    column("Baro Correction", "inHg", |its| {
        inches(its.counted.instruments.setting_shown())
    }),
    column("Indicated Airspeed", "kt", |its| {
        Cell::of(its.air.airspeed, 1)
    }),
    column("Vertical Speed", "fpm", |its| {
        Cell::of(its.air.vertical_speed, 0)
    }),
    column("GPS Vertical Speed", "fpm", |its| {
        Cell::of(its.position.vertical_speed, 0)
    }),
    column("OAT", "deg C", |its| {
        Cell::of(its.air.outside_temperature, 1)
    }),
    column("True Airspeed", "kt", |its| {
        Cell::of(crate::unit::true_airspeed(&its.air), 1)
    }),
    column("Pitch", "deg", |its| Cell::of(its.attitude.pitch, 2)),
    column("Roll", "deg", |its| Cell::of(its.attitude.bank, 2)),
    column("Lateral G", "g", |its| Cell::of(its.attitude.side_force, 2)),
    column("Vertical G", "g", |its| {
        Cell::of(its.attitude.load_factor, 2)
    }),
    column("Ground Speed", "kt", |its| {
        Cell::of(its.ground.ground_speed, 1)
    }),
    column("Ground Track", "deg mag", |its| {
        Cell::of(its.ground.track_shown(), 1)
    }),
    column("Latitude", "deg N", |its| {
        Cell::of(its.position.latitude, 6)
    }),
    column("Longitude", "deg E", |its| {
        Cell::of(its.position.longitude, 6)
    }),
    column("Heading", "deg mag", |its| {
        Cell::number(its.heading.map(|to| to.0), 1)
    }),
    column("HSI Source", "", |its| {
        Cell::Word(match its.course.source {
            Source::Satellites => "GPS",
            Source::Radio(Which::First) => "NAV1",
            Source::Radio(Which::Second) => "NAV2",
        })
    }),
    column("Selected Course", "deg mag", |its| {
        Cell::number(its.course.degrees.map(f64::from), 0)
    }),
    column("COM1", "MHz", |its| megahertz(its, UnitKind::Com, 1)),
    column("COM2", "MHz", |its| megahertz(its, UnitKind::Com, 2)),
    column("NAV1", "MHz", |its| megahertz(its, UnitKind::Nav, 1)),
    column("NAV2", "MHz", |its| megahertz(its, UnitKind::Nav, 2)),
    column("CDI Deflection", "full scale right", |its| {
        Cell::number(its.across(), 3)
    }),
    column("VDI/GP/GS Deflection", "full scale up", |its| {
        Cell::number(its.above(), 3)
    }),
    column("Wind Direction", "deg mag", |its| {
        Cell::number(its.wind.map(|wind| wind.from.0), 0)
    }),
    column("Wind Speed", "kt", |its| {
        Cell::number(its.wind.map(|wind| wind.speed.0), 1)
    }),
    column("Active Waypoint", "", |its| {
        let active = its.counted.plan.navigation().active();
        let end = active.and_then(|active| active.leg().ends_at());
        end.map_or(Cell::Empty, |point| Cell::Name(point.ident))
    }),
    column("Waypoint Distance", "nm", |its| {
        Cell::number(its.ahead.distance_nm, 2)
    }),
    column("Waypoint Bearing", "deg mag", |its| {
        Cell::number(its.ahead.bearing.map(|to| to.0), 1)
    }),
    column("Magnetic Variation", "deg E", |its| {
        Cell::of(its.ground.east, 1)
    }),
    column("Autopilot", "", untold),
    column("AFCS Roll Mode", "", untold),
    column("AFCS Pitch Mode", "", untold),
    column("AFCS Roll Command", "deg", untold),
    column("AFCS Pitch Command", "deg", untold),
    // The words are those of 02177-03b#s1-3-gps-solution-status. No unit says that it has a fix without a height.
    column("GPS Fix", "", |its| {
        let place = its.position.place();
        Cell::Word(match (place, its.position.is_corrected.known()) {
            (None, _) => "ACQUIRING",
            (Some(_), Some(true)) => "3D DIFF NAV",
            (Some(_), _) => "3D NAV",
        })
    }),
    column("GPS Horizontal Alert Limit", "m", untold),
    column("GPS Vertical Alert Limit", "m", untold),
    column("SBAS Horizontal Protection Level", "m", untold),
    column("SBAS Vertical Protection Level", "m", untold),
    column("Fuel Right", "gal", |its| {
        let [_, right] = its.strip().fuel;
        Cell::gauge(right.at, 1)
    }),
    column("Fuel Left", "gal", |its| {
        let [left, _] = its.strip().fuel;
        Cell::gauge(left.at, 1)
    }),
    column("Fuel Flow", "gph", |its| {
        Cell::gauge(its.strip().fuel_flow.at, 1)
    }),
    column("Oil Pressure", "psi", |its| {
        Cell::gauge(its.strip().oil_pressure.at, 1)
    }),
    column("Oil Temperature", "deg F", |its| {
        Cell::gauge(its.strip().oil_temperature.at, 1)
    }),
];

/// What the altimeter is set to.
fn inches(setting: AltimeterSetting) -> Cell {
    match setting.in_unit(PressureUnit::Inches) {
        AltimeterSetting::InchesOfMercury { hundredths } => {
            Cell::Number(f64::from(hundredths) / 100.0, 2)
        }
        // There is no other unit left, and the setting for flight levels has this one.
        AltimeterSetting::Standard | AltimeterSetting::Hectopascals { .. } => {
            Cell::Number(29.92, 2)
        }
    }
}

fn megahertz(its: &Moment<'_>, kind: UnitKind, number: u8) -> Cell {
    let tuned = its.radio(kind, number).active.valid();
    Cell::number(tuned.map(|khz| khz.0 / 1_000.0), 3)
}
