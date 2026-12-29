// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The units of the system, and which of them work.

use avionics_base::readings::{Engine, Message, Readings, State, Told, UnitKind};
use avionics_base::time::Time;

use super::LINES;
use crate::deck::Given;
use crate::engine_strip::hears_sensors;
use crate::faults::{Faults, reported};
use crate::reach;
use crate::unit::has_broken;

/// A unit as the page shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShownUnit {
    /// What it is called.
    pub name: &'static str,
    /// It works, and the display reaches it.
    pub works: bool,
}

/// A unit of the system, by what it says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    /// The integrated avionics unit of this number, in which both radios of this number are.
    Integrated(u8),
    /// What hears the glideslope in the one of this number.
    Slope(u8),
    /// The magnetometer, for which the attitude unit speaks.
    Magnetometer,
    /// Any other.
    Unit(UnitKind, u8),
}

/// Those that this aircraft has, by the alphabet as the page has them.
const UNITS: [(&str, Part); COUNT] = [
    ("ADC1", Part::Unit(UnitKind::AirData, 1)),
    ("AHRS1", Part::Unit(UnitKind::Attitude, 1)),
    ("COM1", Part::Unit(UnitKind::Com, 1)),
    ("COM2", Part::Unit(UnitKind::Com, 2)),
    ("EAU1", Part::Unit(UnitKind::EngineInterface, 1)),
    ("GPS1", Part::Unit(UnitKind::SatelliteReceiver, 1)),
    ("GPS2", Part::Unit(UnitKind::SatelliteReceiver, 2)),
    ("GS1", Part::Slope(1)),
    ("GS2", Part::Slope(2)),
    ("IAU1", Part::Integrated(1)),
    ("IAU2", Part::Integrated(2)),
    ("MAG1", Part::Magnetometer),
    ("MFD1", Part::Unit(UnitKind::Display, 2)),
    ("NAV1", Part::Unit(UnitKind::Nav, 1)),
    ("NAV2", Part::Unit(UnitKind::Nav, 2)),
    ("PFD1", Part::Unit(UnitKind::Display, 1)),
    ("XPDR1", Part::Unit(UnitKind::Transponder, 1)),
];

/// How many there are.
pub(super) const COUNT: usize = 17;

/// By what a unit is judged.
struct Said<'a> {
    now: Time,
    readings: &'a Readings<'a>,
    /// The faults that have a message, however they are told.
    faults: Faults,
}

/// Those in sight below so many others, with these faults beside those that come with the readings.
pub(super) fn in_sight(
    given: Given<'_>,
    faults: Faults,
    above: usize,
) -> [Option<ShownUnit>; LINES] {
    let Given { now, readings, .. } = given;
    let said = Said {
        now,
        readings,
        faults: faults.and(reported(readings, now)),
    };
    let mut lines = [None; LINES];
    for (line, (name, part)) in lines.iter_mut().zip(UNITS.iter().skip(above)) {
        let works = part.works(&said);
        *line = Some(ShownUnit { name, works });
    }
    lines
}

impl Part {
    fn works(self, said: &Said<'_>) -> bool {
        let radio = |kind, number| Self::Unit(kind, number).works(said);
        match self {
            Self::Integrated(number) => {
                !said.faults.stop("IAU", number)
                    && (radio(UnitKind::Com, number) || radio(UnitKind::Nav, number))
            }
            Self::Slope(number) => {
                let slope = heard(said.readings.signals, (UnitKind::Nav, number), said.now);
                let has_failed = slope.is_some_and(|signal| is_failed(signal.hears_slope.state()));
                radio(UnitKind::Nav, number) && !has_failed
            }
            Self::Magnetometer => {
                let speaks_for_it = (UnitKind::Attitude, 1);
                let has_stopped = [speaks_for_it, (UnitKind::Magnetometer, 1)]
                    .into_iter()
                    .any(|unit| said.has_stopped(unit));
                let heading = heard(said.readings.heading, speaks_for_it, said.now);
                !has_stopped && heading.is_some_and(|heading| !is_failed(heading.magnetometer))
            }
            Self::Unit(kind, number) => {
                let unit = (kind, number);
                !said.has_stopped(unit) && speaks(said.readings, unit, said.now)
            }
        }
    }
}

impl Said<'_> {
    /// Whether this unit has a fault with which it is not at work. The list has no words for the hardware of each
    /// unit, but one whose hardware has failed is not at work either.
    fn has_stopped(&self, (kind, number): (UnitKind, u8)) -> bool {
        let name = match kind {
            UnitKind::Com => Some("COM"),
            UnitKind::Nav => Some("NAV"),
            UnitKind::SatelliteReceiver => Some("GPS"),
            UnitKind::EngineInterface => Some("EAU"),
            // The list calls no other one of the page inoperative.
            _ => None,
        };
        has_broken(self.readings, kind, number, self.now)
            || name.is_some_and(|name| self.faults.stop(name, number))
    }
}

/// Whether this unit says something, and of nothing that it measures or does that it has failed. The heading that
/// comes from the unit for the attitude rests on the magnetometer, and the temperature of the air on a probe.
fn speaks(readings: &Readings<'_>, unit: (UnitKind, u8), now: Time) -> bool {
    let (kind, number) = unit;
    match kind {
        UnitKind::Attitude => heard(readings.attitude, unit, now).is_some_and(|told| {
            work([
                told.pitch.state(),
                told.bank.state(),
                told.side_force.state(),
            ])
        }),
        UnitKind::AirData => heard(readings.air, unit, now).is_some_and(|told| {
            let speeds = [told.airspeed.state(), told.vertical_speed.state()];
            work(speeds) && work([told.pressure_altitude.state()])
        }),
        UnitKind::SatelliteReceiver => heard(readings.position, unit, now)
            .is_some_and(|told| work([told.latitude.state(), told.longitude.state()])),
        UnitKind::Transponder => heard(readings.transponders, unit, now)
            .is_some_and(|told| work([told.is_on.state(), told.code.state()])),
        UnitKind::Com | UnitKind::Nav => heard(readings.radios, unit, now)
            .filter(|_| reach::has_power(readings, number, now))
            .is_some_and(|told| work([told.active.state(), told.standby.state()])),
        UnitKind::EngineInterface => {
            let engine = heard(readings.engines, unit, now);
            hears_sensors(readings, now) && engine.is_some_and(|engine| tells(&engine))
        }
        UnitKind::Display => reach::has_power(readings, number, now),
        _ => false,
    }
}

/// Whether the sensors of an engine still tell something. Each is another part than the unit that hears them, but when
/// all that said something have failed at once it is the unit. Basis: assumed.
fn tells(engine: &Engine) -> bool {
    let all = [
        engine.speed.state(),
        engine.oil_pressure.state(),
        engine.oil_temperature.state(),
        engine.fuel_flow.state(),
    ];
    let has = |is_it: fn(State) -> bool| all.into_iter().any(is_it);
    !has(is_failed) || has(|state| state == State::Valid)
}

/// Whether none of these has failed. What has no value has not.
fn work<const N: usize>(states: [State; N]) -> bool {
    !states.into_iter().any(is_failed)
}

/// What this unit says at `now`. None: it is not there.
fn heard<T: Told + Copy>(told: &[Message<T>], unit: (UnitKind, u8), now: Time) -> Option<T> {
    let its = |message: &&Message<T>| {
        let from = message.from().unit();
        (from.kind, from.number) == unit
    };
    told.iter().find(its).map(|message| message.read_at(now))
}

/// A value that no unit can measure is its fault too, and one that is silent is not reached.
const fn is_failed(state: State) -> bool {
    matches!(state, State::Failed(_))
}
