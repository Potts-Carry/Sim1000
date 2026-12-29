// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The fields of the page, and the numbers that are entered in them.

use core::time::Duration;

use avionics_base::readings::{AltimeterSetting, PressureUnit};

use super::Inputs;
use crate::setup::{Setup, TemperatureUnit, TimeSetting};
use crate::setup_page::{NumberEntry, Shape};

/// Where the cursor can stand, in the order in which the large ring goes through them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Field {
    /// The number of the flight plan.
    Plan,
    /// All of its legs, or one of them.
    Legs,
    /// The first waypoint.
    From,
    /// The second one.
    To,
    /// The time of the departure.
    Departure,
    /// The speed over the ground.
    GroundSpeed,
    /// The fuel in an hour.
    FuelFlow,
    /// The fuel on board.
    Fuel,
    /// What the airspeed indicator shows.
    Airspeed,
    /// What the altimeter shows.
    Altitude,
    /// What that is set to.
    Setting,
    /// The temperature at the probe.
    Temperature,
}

/// Those with a number.
const NUMBERS: [Field; 8] = [
    Field::Departure,
    Field::GroundSpeed,
    Field::FuelFlow,
    Field::Fuel,
    Field::Airspeed,
    Field::Altitude,
    Field::Setting,
    Field::Temperature,
];

/// Minutes of a day.
const DAY_MIN: i32 = 24 * 60;

const fn digits(largest: &'static [u8]) -> Shape {
    Shape {
        has_sign: false,
        largest,
    }
}

/// In which units the crew enters a number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Entered {
    time: TimeSetting,
    temperature: TemperatureUnit,
    pressure: PressureUnit,
}

impl Entered {
    pub(super) const fn new(setup: &Setup, pressure: PressureUnit) -> Self {
        Self {
            time: setup.time,
            temperature: setup.units.temperature,
            pressure,
        }
    }
}

/// The nearest whole number.
fn whole(value: f64) -> i32 {
    libm::round(value) as i32
}

impl Field {
    /// Whether the crew enters a number in it.
    #[must_use]
    pub fn is_number(self) -> bool {
        self >= Self::Departure
    }

    /// The one so many `clicks` further on, and not beyond the first and the last. The two of the plan are there for
    /// that, and the two waypoints when the way goes by those. The numbers are there in the manual mode alone.
    pub(super) fn after(self, clicks: i8, first: [Self; 2], is_manual: bool) -> Self {
        let numbers = NUMBERS.into_iter().filter(|_| is_manual);
        let fields = || first.into_iter().chain(numbers.clone());
        let at = fields().position(|field| field == self).unwrap_or(0);
        let last = fields().count().saturating_sub(1);
        let to = at.saturating_add_signed(clicks.into()).min(last);
        fields().nth(to).unwrap_or(self)
    }

    /// How its number is entered. None: it has none.
    fn shape(self, by: Entered) -> Option<Shape> {
        Some(match self {
            Self::Departure => digits(&[2, 9, 5, 9]),
            Self::GroundSpeed | Self::FuelFlow | Self::Fuel | Self::Airspeed => digits(&[9, 9, 9]),
            Self::Altitude => Shape {
                has_sign: true,
                largest: &[9, 9, 9, 9, 9],
            },
            Self::Setting => match by.pressure {
                PressureUnit::Inches => digits(&[3, 9, 9, 9]),
                PressureUnit::Hectopascals => digits(&[1, 9, 9, 9]),
            },
            Self::Temperature => Shape {
                has_sign: true,
                largest: &[9, 9, 9],
            },
            Self::Plan | Self::Legs | Self::From | Self::To => return None,
        })
    }

    /// An entry that begins with what stands in it.
    pub(super) fn entry(self, inputs: &Inputs, by: Entered) -> Option<NumberEntry> {
        let number = match self {
            Self::Departure => inputs.departure.and_then(|utc| {
                // A clock leaves out the seconds that have passed.
                let minutes = by.time.time_of_day(utc)?.as_secs() / 60;
                let hours = i32::try_from(minutes / 60).ok()?;
                let minutes = i32::try_from(minutes % 60).ok()?;
                Some(hours.saturating_mul(100).saturating_add(minutes))
            }),
            Self::GroundSpeed => inputs.ground_speed.map(whole),
            Self::FuelFlow => inputs.fuel_flow.map(|flow| whole(flow * 10.0)),
            Self::Fuel => inputs.fuel.map(whole),
            Self::Airspeed => inputs.airspeed.map(whole),
            Self::Altitude => inputs.altitude.map(whole),
            Self::Setting => inputs.setting.map(|setting| figures(setting, by.pressure)),
            Self::Temperature => inputs
                .temperature
                .map(|celsius| whole(by.temperature.of(celsius))),
            Self::Plan | Self::Legs | Self::From | Self::To => None,
        };
        Some(NumberEntry::of(number, self.shape(by)?))
    }

    /// Takes this number over. False: it can be none of this field.
    pub(super) fn accept(self, number: i32, inputs: &mut Inputs, by: Entered) -> bool {
        let value = Some(f64::from(number));
        match self {
            Self::Departure => {
                let (hours, minutes) = (number / 100, number % 100);
                let told = hours.saturating_mul(60).saturating_add(minutes);
                if told >= DAY_MIN {
                    return false;
                }
                let told = Duration::try_from_secs_f64(f64::from(told) * 60.0).ok();
                inputs.departure = told.and_then(|told| by.time.universal(told));
            }
            Self::GroundSpeed => inputs.ground_speed = value,
            Self::FuelFlow => inputs.fuel_flow = value.map(|tenths| tenths / 10.0),
            Self::Fuel => inputs.fuel = value,
            Self::Airspeed => inputs.airspeed = value,
            Self::Altitude => inputs.altitude = value,
            Self::Setting => {
                let setting = u16::try_from(number)
                    .ok()
                    .and_then(|number| set_to(number, by.pressure));
                if setting.is_none() {
                    return false;
                }
                inputs.setting = setting;
            }
            Self::Temperature => {
                inputs.temperature = value.map(|shown| by.temperature.celsius(shown));
            }
            Self::Plan | Self::Legs | Self::From | Self::To => return false,
        }
        true
    }
}

/// The figures of a setting in this unit: hundredths of an inch, or whole hectopascals.
#[must_use]
pub fn figures(setting: AltimeterSetting, unit: PressureUnit) -> i32 {
    match setting.turned(0, unit) {
        AltimeterSetting::InchesOfMercury { hundredths } => hundredths.into(),
        AltimeterSetting::Hectopascals { whole } => whole.into(),
        // A click of none has figures.
        AltimeterSetting::Standard => 0,
    }
}

/// The setting with these figures. None: no altimeter can be set to it.
fn set_to(number: u16, unit: PressureUnit) -> Option<AltimeterSetting> {
    let setting = match unit {
        PressureUnit::Inches => AltimeterSetting::InchesOfMercury { hundredths: number },
        PressureUnit::Hectopascals => AltimeterSetting::Hectopascals { whole: number },
    };
    // The knob holds one that is beyond its ends at the end.
    (setting.turned(0, unit) == setting).then_some(setting)
}

#[cfg(test)]
mod tests;
