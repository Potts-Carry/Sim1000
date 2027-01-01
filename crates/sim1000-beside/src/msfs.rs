// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Microsoft Flight Simulator as the simulator beside the deck.
//!
//! **No flight has shown it yet.** What nobody has seen there is not shown here: it has no data.
//!
//! - The code of the transponder, since the unit in which the simulator tells it is not known.
//! - The volts and the amperes, since it is not known which of the simulator's buses and batteries is
//!   which of this aircraft.
//! - What feeds the units. So they go on without power, but for a radio to talk with that says itself
//!   that it has none.
//!
//! The distances, the markers and the letters of the stations are not read either.
//!
//! **It only reads.** What the crew does to a radio or to the transponder is refused, and there is no
//! autopilot. A frequency that the crew turns to goes from the display again after a second, as with any
//! radio that does not take it.
//!
//! In the menus of the simulator nobody flies. Time goes on there without it, and the displays have no data.

use std::convert::Infallible;
use std::fmt::Display;
use std::net::SocketAddr;
use std::time::{Duration, Instant};

use avionics_afcs::demand::ServoDemand;
use avionics_base::readings::{Knots, Range, Readings, Volts};
use avionics_base::step::{Events, Pacer};
use avionics_base::transponder::Squawk;
use avionics_base::tuning::{Listen, Tune};
use avionics_msfs::{
    AttitudeUnit, EngineSensors, Installation, Msfs, Powerplant, Ranges, Resolution, Sensed,
    Sensors, SimConnect, Simulation,
};
use sim1000_cockpit::{Observation, Turn};

use crate::flight::FlightError;
use crate::simulator::Simulator;

/// What the log says once, as the deck begins.
pub(crate) const READS_ONLY: &str = "flies beside Microsoft Flight Simulator and only reads there: \
    it sets no radio and no transponder, and has no autopilot";

/// Why nothing is set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the deck only reads from Microsoft Flight Simulator")]
struct ReadsOnly;

/// The aircraft in the simulator that is behind `L`, with its sensors.
#[derive(Debug)]
pub(crate) struct Aircraft<L> {
    msfs: Msfs<L>,
    sensors: Sensors,
    /// When the turn before the last was, and the last.
    turned: [Option<Instant>; 2],
    /// Time has gone on in the menus. So the clock of the flight does not follow from before.
    was_in_menus: bool,
}

impl Aircraft<SimConnect> {
    /// Calls the simulator that listens at `address` on this computer, now and until it is there.
    pub(crate) fn at(address: SocketAddr) -> Result<Self, FlightError> {
        Self::behind(SimConnect::at(address, "Sim1000")?)
    }
}

impl<L: avionics_msfs::Simulator> Aircraft<L> {
    /// The same behind any `link`.
    pub(crate) fn behind(link: L) -> Result<Self, FlightError> {
        let fitted = fitted().ok_or(FlightError::Fitted)?;
        Ok(Self {
            msfs: Msfs::open(link, fitted),
            sensors: Sensors::new(fitted),
            turned: [None; 2],
            was_in_menus: false,
        })
    }

    /// A turn in the menus: time goes on, and nobody says anything.
    fn in_menus(&mut self, pacer: &mut Pacer) -> Turn<Seen> {
        self.was_in_menus = true;
        let [before, now] = self.turned;
        let passed = now
            .zip(before)
            .map(|(now, before)| now.saturating_duration_since(before));
        Turn {
            steps: pacer.frame(passed.unwrap_or_default()),
            clock_set: None,
            is_new_flight: false,
            seen: None,
            changes: Vec::new(),
        }
    }
}

impl<L: avionics_msfs::Simulator<Error = Infallible>> Simulator for Aircraft<L> {
    const NAME: &'static str = "Microsoft Flight Simulator";
    const SILENT: Simulation = Simulation::Silent;
    type Simulation = Simulation;
    type Heard = avionics_msfs::Turn;
    type Seen = Seen;

    fn turn_blocking(&mut self, now: Instant) -> Result<Self::Heard, FlightError> {
        let [_, before] = self.turned;
        self.turned = [before, Some(now)];
        let Ok(turn) = self.msfs.turn_blocking(now);
        Ok(turn)
    }

    fn simulation(heard: &Self::Heard) -> Simulation {
        heard.simulation
    }

    fn is_paused(simulation: Simulation) -> bool {
        simulation == Simulation::Paused
    }

    fn is_gone(simulation: Simulation) -> bool {
        matches!(simulation, Simulation::NoFlight | Simulation::Silent)
    }

    fn turn(&mut self, heard: &Self::Heard, pacer: &mut Pacer, events: &mut Events) -> Turn<Seen> {
        if heard.simulation == Simulation::NoFlight {
            return self.in_menus(pacer);
        }
        let (steps, mut clock_set) = heard.go_on(pacer, events);
        let record = heard.record.as_ref();
        if let Some(micros) = record.and_then(avionics_msfs::Record::clock)
            && std::mem::take(&mut self.was_in_menus)
        {
            clock_set = clock_set.or_else(|| Some(pacer.set_clock(micros, events)));
        }
        let seen = record.and_then(|record| self.sensors.sense(record, pacer));
        Turn {
            steps,
            clock_set,
            is_new_flight: heard.is_new_flight,
            seen: seen.map(Seen),
            changes: Vec::new(),
        }
    }

    fn tune(&mut self, _: &Tune, _: Instant) -> Result<(), impl Display> {
        Err(ReadsOnly)
    }

    fn listen(&mut self, _: &Listen, _: Instant) -> Result<(), impl Display> {
        Err(ReadsOnly)
    }

    const HAS_SERVOS: bool = false;

    fn fly(&mut self, _: &ServoDemand, _: Instant) {}

    fn squawk(&mut self, _: &Squawk, _: Instant) -> Result<(), impl Display> {
        Err(ReadsOnly)
    }
}

/// What the sensors in the simulator say.
#[derive(Debug)]
pub(crate) struct Seen(Sensed);

impl Observation for Seen {
    fn readings(&self) -> Readings<'_> {
        self.0.readings()
    }
}

/// What is fitted in the light single with two displays. Requirement CNS-058 names what the radios to
/// talk with can be tuned to. The other ranges are those of the same aircraft in X-Plane. Basis: assumed.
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
        attitude: AttitudeUnit {
            resolution: Resolution::new(FINEST_DEG)?,
            buses: None,
            least: Volts(10.0),
            alignment: ALIGNMENT,
        },
        coms: 2,
        navs: 2,
        transponder: false,
        // No knob of the cockpit turns one of this deck.
        keys: &[],
        buses: &[],
        // A display without a word on its supply is taken to have it.
        displays: 0,
        powerplant: powerplant()?,
        pitch_trim: false,
        least_speed_for_track: Knots(3.0),
    })
}

/// The smallest difference of pitch, bank and heading that is measured, degrees: less than a pixel of the
/// display. Basis: assumed.
const FINEST_DEG: f64 = 0.05;
/// How long the unit for them aligns after it has failed. Basis: assumed.
const ALIGNMENT: Duration = Duration::from_secs(45);

/// The engine with its four cylinders and the two tanks. The ranges are wider than the gauges. Basis:
/// assumed. The simulator has one temperature for all the cylinders.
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
        batteries: 0,
    })
}

#[cfg(test)]
mod tests;
