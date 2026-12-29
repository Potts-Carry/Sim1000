// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! X-Plane as the simulator beside the deck.

use std::fmt::Display;
use std::net::SocketAddr;
use std::time::Instant;

use avionics_base::readings::{Bearing, Feet, Knots, Range, Readings, Volts};
use avionics_base::step::{Events, Pacer};
use avionics_base::transponder::Squawk;
use avionics_base::tuning::Tune;
use avionics_xplane::{
    Change, DmeTuning, EngineSensors, Installation, Powerplant, Ranges, Sensed, Sensors,
    Simulation, Supplies, Supply, XPlane,
};
use sim1000_avionics::tuning::Listen;
use sim1000_avionics::unit::Act;
use sim1000_cockpit::{Observation, Turn};
use thiserror::Error;

use crate::flight::FlightError;
use crate::simulator::Simulator;

/// The aircraft in X-Plane with its sensors.
#[derive(Debug)]
pub(crate) struct Aircraft {
    xplane: XPlane,
    sensors: Sensors,
}

impl Aircraft {
    /// Listens to the X-Plane that listens at `address`.
    pub(crate) fn open(address: SocketAddr) -> Result<Self, FlightError> {
        let fitted = fitted().ok_or(FlightError::Fitted)?;
        Ok(Self {
            xplane: XPlane::open(address, fitted)?,
            sensors: Sensors::new(fitted),
        })
    }
}

impl Simulator for Aircraft {
    const NAME: &'static str = "X-Plane";
    const SILENT: Simulation = Simulation::Silent;
    type Simulation = Simulation;
    type Heard = avionics_xplane::Turn;
    type Seen = Seen;

    fn turn_blocking(&mut self, now: Instant) -> Result<Self::Heard, FlightError> {
        Ok(self.xplane.turn_blocking(now)?)
    }

    fn simulation(heard: &Self::Heard) -> Simulation {
        heard.simulation
    }

    fn is_paused(simulation: Simulation) -> bool {
        matches!(simulation, Simulation::Paused | Simulation::Replays)
    }

    fn turn(&mut self, heard: &Self::Heard, pacer: &mut Pacer, events: &mut Events) -> Turn<Seen> {
        turn(heard, &mut self.sensors)(pacer, events)
    }

    fn tune(&mut self, tune: &Tune, now: Instant) -> Result<(), impl Display> {
        self.xplane.tune(tune, now)
    }

    fn listen(&mut self, _: &Listen, _: Instant) -> Result<(), impl Display> {
        Err::<(), _>(NoWay)
    }

    fn squawk(&mut self, squawk: &Squawk, now: Instant) -> Result<(), impl Display> {
        self.xplane.squawk(squawk, now)
    }
}

/// The link to X-Plane has no words yet for the volume of a radio and for its letters. Until it has, the plugin in the
/// cockpit can leave the knobs of the volume to X-Plane, and the displays show what they do there.
#[derive(Debug, Error)]
#[error(
    "X-Plane cannot be asked for the volume and the letters of a radio yet: leave `nvol*` and `cvol*` to it"
)]
struct NoWay;

/// What the sensors in X-Plane say.
#[derive(Debug)]
pub(crate) struct Seen(Sensed);

impl Observation for Seen {
    fn readings(&self) -> Readings<'_> {
        self.0.readings()
    }
}

/// What is fitted in the light single with two displays. Requirement CNS-058 names what the radios to
/// talk with can be tuned to. The other ranges are wide enough for any flight of such an aircraft, and
/// keep out what no sensor can say. Basis: assumed.
fn fitted() -> Option<Installation> {
    let ranges = Ranges {
        pitch: Range::new(-90.0, 90.0)?,
        bank: Range::new(-180.0, 180.0)?,
        side_force: Range::new(-4.0, 4.0)?,
        load_factor: Range::new(-10.0, 10.0)?,
        turn: Range::new(-200.0, 200.0)?,
        bearing: Range::new(0.0, 360.0)?,
        airspeed: Range::new(0.0, 400.0)?,
        mach: Range::new(0.0, 1.0)?,
        outside_temperature: Some(Range::new(-90.0, 70.0)?),
        pressure_altitude: Range::new(-2_000.0, 50_000.0)?,
        vertical_speed: Range::new(-20_000.0, 20_000.0)?,
        ground_speed: Range::new(0.0, 1_000.0)?,
        latitude: Range::new(-90.0, 90.0)?,
        longitude: Range::new(-180.0, 180.0)?,
        height_above_sea: Range::new(-1_500.0, 60_000.0)?,
        variation: Range::new(-180.0, 180.0)?,
        com: Range::new(118_000.0, 136_990.0)?,
        nav: Range::new(108_000.0, 117_950.0)?,
        volts: Range::new(0.0, 60.0)?,
        load: Range::new(-500.0, 500.0)?,
    };
    Some(Installation {
        ranges,
        coms: 2,
        navs: 2,
        transponder: true,
        dme: Some(DISTANCES),
        markers: true,
        letters: true,
        audio: true,
        buses: 2,
        powerplant: powerplant()?,
        supplies: SUPPLIES,
        pitch_trim: false,
        least_speed_for_track: Knots(3.0),
    })
}

/// The unit for distances goes by the first radio to navigate by. X-Plane has one with a frequency of its own
/// too, but this deck cannot tune that. Basis: assumed.
const DISTANCES: DmeTuning = DmeTuning::Radio(1);

/// What feeds the units: either bus, but the second radio, the transponder, the unit for distances and the
/// receiver for markers hang on the first bus alone. A unit gives up below ten volts, which tells a dead bus
/// from a weak battery. Basis: assumed, from the electrical system that X-Plane gives this aircraft. No
/// flight has shown it yet.
const SUPPLIES: Supplies = Supplies {
    attitude: EITHER,
    air_data: EITHER,
    receiver: EITHER,
    engine_interface: EITHER,
    coms: [EITHER, FIRST],
    navs: [EITHER, FIRST],
    transponder: FIRST,
    dme: FIRST,
    markers: FIRST,
};
const LEAST: Volts = Volts(10.0);
const EITHER: Option<Supply> = Some(Supply {
    buses: &[1, 2],
    least: LEAST,
});
const FIRST: Option<Supply> = Some(Supply {
    buses: &[1],
    least: LEAST,
});

/// The engine with its four cylinders, the two tanks and the two batteries, and the sensors that the
/// engine strip shows. The ranges are wider than the gauges. Basis: assumed.
fn powerplant() -> Option<Powerplant> {
    let hot = Range::new(-60.0, 1_200.0);
    Some(Powerplant {
        engines: 1,
        each: EngineSensors {
            speed: Range::new(0.0, 5_000.0),
            oil_pressure: Range::new(0.0, 200.0),
            oil_temperature: hot,
            fuel_flow: Range::new(0.0, 400.0),
            cylinders: 4,
            exhaust: hot,
            head: hot,
            ..EngineSensors::NONE
        },
        tanks: 2,
        fuel: Range::new(0.0, 400.0),
        batteries: 2,
        ..Powerplant::NONE
    })
}

/// Turns what X-Plane brought into a turn of the deck.
fn turn(
    heard: &avionics_xplane::Turn,
    sensors: &mut Sensors,
) -> impl FnOnce(&mut Pacer, &mut Events) -> Turn<Seen> {
    |pacer, events| {
        let (steps, clock_set) = heard.go_on(pacer, events);
        let record = heard.record.as_ref();
        let seen = record.and_then(|record| sensors.sense(record, pacer));
        let changes = heard
            .changes
            .iter()
            .copied()
            .filter_map(change_to_act)
            .collect();
        Turn {
            steps,
            clock_set,
            is_new_flight: heard.is_new_flight,
            seen: seen.map(Seen),
            changes,
        }
    }
}

fn change_to_act(change: Change) -> Option<Act> {
    match change {
        Change::Altimeter(setting) => Some(Act::SelectAltimeter(setting)),
        Change::Heading(Bearing(deg)) => (deg.is_finite() && (0.0..=360.0).contains(&deg))
            .then_some(Act::SelectHeading(deg.round() as u16)),
        Change::Altitude(Feet(ft)) => {
            let rounded = ft.round();
            (rounded.is_finite()
                && rounded >= f64::from(i32::MIN)
                && rounded <= f64::from(i32::MAX))
            .then_some(Act::SelectAltitude(rounded as i32))
        }
        Change::Course {
            nav,
            course: Bearing(deg),
        } => (deg.is_finite() && (0.0..=360.0).contains(&deg)).then_some(Act::SelectCourse {
            nav,
            degrees: deg.round() as u16,
        }),
    }
}

#[cfg(test)]
mod tests;
