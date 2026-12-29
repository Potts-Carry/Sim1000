// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the page works out from its entries. A value that is missing takes with it whatever needs it.

use core::time::Duration;

use avionics_base::calendar::DAY_S;
use avionics_base::earth::{FEET_PER_METRE, LatLon};
use avionics_base::laws;
use avionics_base::readings::{AltimeterSetting, Celsius, Feet, Knots, Mach};
use avionics_base::sun::rise_and_set;
use libm::pow;

use crate::data_bar::MOST;
use crate::setup::TimeSetting;

const HOUR_S: f64 = 3_600.0;
/// The freezing point of water, kelvin.
const FREEZING_K: f64 = 273.15;
/// The standard atmosphere below 11 km, ICAO Doc 7488: at sea level, how much colder it gets with each metre, and the
/// power with which its density falls along with the temperature.
const SEA_PA: f64 = 101_325.0;
const SEA_K: f64 = 288.15;
const LAPSE_K_M: f64 = 0.006_5;
const DENSITY_POWER: f64 = 4.255_88;
/// The share of the density at sea level that is left at 11 km.
const LEAST_DENSITY: f64 = 0.297_08;
/// The air at a probe is warmer than still air by this part of its temperature for each square of the Mach number.
const PROBE: f64 = 0.2;

/// What goes into the figures: 02177-03b#s5-7.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Inputs {
    /// Since midnight in universal time.
    pub departure: Option<Duration>,
    /// Knots over the ground.
    pub ground_speed: Option<f64>,
    /// Gallons an hour.
    pub fuel_flow: Option<f64>,
    /// Gallons.
    pub fuel: Option<f64>,
    /// Knots that the airspeed indicator shows.
    pub airspeed: Option<f64>,
    /// Feet that the altimeter shows.
    pub altitude: Option<f64>,
    /// What that is set to.
    pub setting: Option<AltimeterSetting>,
    /// Degrees Celsius at the probe, which the flight warms.
    pub temperature: Option<f64>,
}

/// The way for which the page works everything out.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Way {
    /// How long it is, in nautical miles.
    pub(super) nm: Option<f64>,
    /// How far it is from the place of the departure to where it begins. That is another one for a leg in the middle
    /// of a stored plan. None where the way to there is not known whole.
    pub(super) before_nm: Option<f64>,
    /// Its course at the beginning, when it is a single leg, from the north of the display.
    pub(super) track: Option<u16>,
    /// Where it ends.
    pub(super) to: Option<LatLon>,
}

impl Way {
    /// How far it is from the place of the departure to its end.
    fn length_from_departure(&self) -> Option<f64> {
        Some(self.before_nm? + self.nm?)
    }
}

/// The figures of the way.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TripStats {
    /// Its course, whole degrees from 1 to 360 from the north of the display. None for more than one leg.
    pub track: Option<u16>,
    /// Nautical miles.
    pub distance: Option<f64>,
    /// How long it takes.
    pub enroute: Option<Duration>,
    /// The time of day at its end, in the form that the crew has chosen.
    pub arrival: Option<Duration>,
    /// When the sun rises and sets there on that day, in the same form.
    pub sun: [Option<Duration>; 2],
}

/// The figures of the fuel.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FuelStats {
    /// Nautical miles with a gallon.
    pub efficiency: Option<f64>,
    /// How long the fuel on board lasts.
    pub endurance: Option<Duration>,
    /// The gallons that are left at the end of the way, and nought when there are not enough.
    pub remaining: Option<f64>,
    /// How long those last.
    pub remaining_endurance: Option<Duration>,
    /// The gallons from the departure to the end of the way.
    pub required: Option<f64>,
    /// Nautical miles with the fuel on board.
    pub range: Option<f64>,
}

/// The figures of the air.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct OtherStats {
    /// The altitude at which the standard atmosphere is as thin, feet.
    pub density_altitude: Option<f64>,
    /// Knots through the air.
    pub airspeed: Option<f64>,
}

/// So many hours. None for what is no time, and for more than the page has room for.
fn time(hours: f64) -> Option<Duration> {
    let time = Duration::try_from_secs_f64(hours * HOUR_S).ok();
    time.filter(|time| *time < MOST)
}

/// A speed or a flow by which something can be divided.
fn moving(value: Option<f64>) -> Option<f64> {
    value.filter(|value| *value > 0.0)
}

impl Inputs {
    /// For so many nautical miles.
    fn hours(&self, nm: f64) -> Option<f64> {
        Some(nm / moving(self.ground_speed)?)
    }

    /// Those of the way, begun on the day that `began_s` after 1970 at midnight in universal time.
    pub(super) fn trip(&self, way: &Way, day_s: Option<f64>, clock: TimeSetting) -> TripStats {
        let arrives = || self.hours(way.length_from_departure()?);
        let since_midnight = || Some(self.departure?.as_secs_f64() + arrives()? * HOUR_S);
        let told = |utc_s: f64| {
            let of_day = Duration::try_from_secs_f64(libm::fmod(utc_s, DAY_S)).ok()?;
            clock.time_of_day(of_day)
        };
        let sun = || rise_and_set(way.to?, day_s? + since_midnight()?);
        TripStats {
            track: way.track,
            distance: way.nm,
            enroute: way.nm.and_then(|nm| self.hours(nm)).and_then(time),
            arrival: since_midnight().and_then(told),
            sun: sun().map_or([None; 2], |both| both.map(told)),
        }
    }

    /// Those of the fuel. What is left at the end of the way counts what is flown before it, as the time there does:
    /// 02177-03b#s5-7-fuel-statistics, and assumed for a leg in the middle of a stored plan.
    pub(super) fn fuel(&self, way: &Way) -> FuelStats {
        let lasts = |gallons: f64| Some(gallons / moving(self.fuel_flow)?);
        let on_board = self.fuel.and_then(lasts);
        let hours = way.length_from_departure().and_then(|nm| self.hours(nm));
        let required = hours.zip(self.fuel_flow).map(|(hours, flow)| hours * flow);
        let left = self.fuel.zip(required).map(|(fuel, needs)| fuel - needs);
        let left = left.map(|left| left.max(0.0));
        FuelStats {
            efficiency: moving(self.fuel_flow)
                .zip(self.ground_speed)
                .map(|(flow, speed)| speed / flow),
            endurance: on_board.and_then(time),
            remaining: left,
            // Where there is not enough there is no time that it lasts: 02177-03b#fig-5-44.
            remaining_endurance: moving(left).and_then(lasts).and_then(time),
            required,
            range: on_board
                .zip(self.ground_speed)
                .map(|(hours, speed)| hours * speed),
        }
    }

    /// Those of the air.
    pub(super) fn other(&self) -> OtherStats {
        let Some((static_pa, mach)) = self.pressures() else {
            return OtherStats::default();
        };
        let still_k = self
            .temperature
            .map(|probe_c| (probe_c + FREEZING_K) / warmed(mach));
        let still_c = still_k.map(|kelvin| Celsius(kelvin - FREEZING_K));
        let airspeed = still_c.and_then(|still| laws::true_airspeed(mach, still));
        OtherStats {
            // Air of a temperature that the law of the speed refuses is none.
            density_altitude: airspeed
                .zip(still_k)
                .and_then(|(_, kelvin)| density_altitude(static_pa, kelvin)),
            airspeed: airspeed.map(|speed| speed.0),
        }
    }

    /// The pressure around the aircraft, pascals, and its Mach number.
    fn pressures(&self) -> Option<(f64, Mach)> {
        // What an altimeter shows is that much more than the altitude in the standard atmosphere everywhere.
        let shift = laws::altitude(Feet(0.0), self.setting?)?;
        let static_pa = laws::static_pressure(Feet(self.altitude? - shift.0))?;
        let impact_pa = laws::impact_pressure(Knots(self.airspeed?))?;
        Some((static_pa, laws::mach(impact_pa, static_pa)?))
    }

    /// The temperature that a probe has in air of `still` degrees Celsius, by the other entries.
    pub(super) fn at_the_probe(&self, still: Celsius) -> Option<f64> {
        let (_, mach) = self.pressures()?;
        Some((still.0 + FREEZING_K) * warmed(mach) - FREEZING_K)
    }
}

/// How many times warmer the air at a probe is than still air, in kelvin.
fn warmed(mach: Mach) -> f64 {
    1.0 + PROBE * mach.0 * mach.0
}

/// The altitude at which the standard atmosphere is as thin as air of this pressure and temperature, feet. None from
/// 11 km on, where another law begins.
fn density_altitude(static_pa: f64, kelvin: f64) -> Option<f64> {
    let share = static_pa / SEA_PA * SEA_K / kelvin;
    let metres = SEA_K / LAPSE_K_M * (1.0 - pow(share, 1.0 / DENSITY_POWER));
    (share >= LEAST_DENSITY).then_some(metres * FEET_PER_METRE)
}

#[cfg(test)]
mod tests;
