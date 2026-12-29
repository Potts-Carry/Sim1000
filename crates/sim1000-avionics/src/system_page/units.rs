// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The units of the system, and which of them work.

use avionics_base::readings::{Message, Readings, State, Told, Unit, UnitKind};
use avionics_base::time::Time;

use super::LINES;
use crate::deck::Given;
use crate::engine_strip::hears_sensors;
use crate::faults::reported::stops;
use crate::reach;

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

/// Those in sight below so many others.
pub(super) fn in_sight(given: Given<'_>, above: usize) -> [Option<ShownUnit>; LINES] {
    let mut lines = [None; LINES];
    for (line, (name, part)) in lines.iter_mut().zip(UNITS.iter().skip(above)) {
        let works = part.works(given.readings, given.now);
        *line = Some(ShownUnit { name, works });
    }
    lines
}

impl Part {
    fn works(self, readings: &Readings<'_>, now: Time) -> bool {
        let radio = |kind, number| Self::Unit(kind, number).works(readings, now);
        match self {
            Self::Integrated(number) => {
                radio(UnitKind::Com, number) || radio(UnitKind::Nav, number)
            }
            Self::Slope(number) => {
                let slope = heard(readings.signals, (UnitKind::Nav, number), now);
                let has_failed = slope.is_some_and(|signal| is_failed(signal.hears_slope.state()));
                radio(UnitKind::Nav, number) && !has_failed
            }
            Self::Magnetometer => {
                let speaks_for_it = (UnitKind::Attitude, 1);
                let has_stopped = [speaks_for_it, (UnitKind::Magnetometer, 1)]
                    .into_iter()
                    .any(|unit| has_stopped(readings, unit, now));
                let heading = heard(readings.heading, speaks_for_it, now);
                !has_stopped && heading.is_some_and(|heading| !is_failed(heading.magnetometer))
            }
            Self::Unit(kind, number) => {
                let unit = (kind, number);
                !has_stopped(readings, unit, now) && speaks(readings, unit, now)
            }
        }
    }
}

/// Whether this unit reports a fault with which it is not at work.
fn has_stopped(readings: &Readings<'_>, (kind, number): (UnitKind, u8), now: Time) -> bool {
    let unit = Unit { kind, number };
    let mut its = readings
        .faults
        .iter()
        .filter(|told| told.from().unit() == unit);
    its.any(|told| {
        let fault = told.read_at(now).fault.known();
        fault.is_some_and(|fault| stops(unit, fault))
    })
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
        UnitKind::EngineInterface => hears_sensors(readings, now),
        UnitKind::Display => reach::has_power(readings, number, now),
        _ => false,
    }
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
