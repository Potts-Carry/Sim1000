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
//! **It only reads, unless it is told to write.** Then it sets the frequencies of the radios, and
//! nothing else.

use std::convert::Infallible;
use std::fmt::Display;
use std::net::SocketAddr;
use std::time::{Duration, Instant};

use avionics_base::readings::{Knots, Range, Readings, Volts};
use avionics_base::step::{Events, Pacer};
use avionics_base::transponder::Squawk;
use avionics_base::tuning::Tune;
use avionics_msfs::simulator::Event;
use avionics_msfs::{
    AttitudeUnit, EngineSensors, Installation, Msfs, Powerplant, Ranges, Resolution, Sensed,
    Sensors, SimConnect, Simulation, SquawkError, TuneError,
};
use sim1000_avionics::deck::Hand;
use sim1000_avionics::softkeys;
use sim1000_avionics::unit::Act;
use sim1000_cockpit::{Observation, Turn};

use crate::flight::FlightError;
use crate::simulator::Simulator;

/// What the knobs in the simulator's cockpit send for the selected heading, whole degrees, and for the
/// selected altitude, feet. Both are finished values and no clicks. That was seen in a flight of another
/// deck; the numbers themselves were not seen yet.
const HEADING: &str = "HEADING_BUG_SET";
const ALTITUDE: &str = "AP_ALT_VAR_SET_ENGLISH";

/// What the deck does by a key event. A number that no heading can be does nothing.
fn act(event: &Event) -> Option<Act> {
    match event.name {
        HEADING => event.value.try_into().ok().map(Act::SelectHeading),
        // Below the sea it is there in the two's complement.
        ALTITUDE => Some(Act::SelectAltitude(event.value.cast_signed().abs())),
        _ => None,
    }
}

/// Why nothing is set.
#[derive(Debug, thiserror::Error)]
enum Refused {
    #[error("nothing is written without --msfs-writes")]
    ReadsOnly,
    #[error(transparent)]
    Tune(#[from] TuneError),
    #[error(transparent)]
    Squawk(#[from] SquawkError),
}

/// The aircraft in the simulator that is behind `L`, with its sensors.
#[derive(Debug)]
pub(crate) struct Aircraft<L> {
    msfs: Msfs<L>,
    sensors: Sensors,
    /// Whether the radios are tuned.
    writes: bool,
}

impl Aircraft<SimConnect> {
    /// Calls the simulator that listens at `address` on this computer, now and until it is there.
    pub(crate) fn at(address: SocketAddr, writes: bool) -> Result<Self, FlightError> {
        Self::behind(SimConnect::at(address, "Sim1000")?, writes)
    }
}

impl<L: avionics_msfs::Simulator> Aircraft<L> {
    /// The same behind any `link`.
    pub(crate) fn behind(link: L, writes: bool) -> Result<Self, FlightError> {
        let fitted = fitted().ok_or(FlightError::Fitted)?;
        Ok(Self {
            msfs: Msfs::open(link, fitted),
            sensors: Sensors::new(fitted),
            writes,
        })
    }

    /// The way to its radios, if they may be tuned.
    const fn written(&mut self) -> Result<&mut Msfs<L>, Refused> {
        if self.writes {
            Ok(&mut self.msfs)
        } else {
            Err(Refused::ReadsOnly)
        }
    }

    fn set_radio(&mut self, tune: &Tune, now: Instant) -> Result<(), Refused> {
        Ok(self.written()?.tune(tune, now)?)
    }

    fn set_transponder(&mut self, squawk: &Squawk, now: Instant) -> Result<(), Refused> {
        Ok(self.written()?.squawk(squawk, now)?)
    }
}

impl<L: avionics_msfs::Simulator<Error = Infallible>> Simulator for Aircraft<L> {
    const NAME: &'static str = "Microsoft Flight Simulator";
    const SILENT: Simulation = Simulation::Silent;
    type Simulation = Simulation;
    type Heard = avionics_msfs::Turn;
    type Seen = Seen;

    fn turn_blocking(&mut self, now: Instant) -> Result<Self::Heard, FlightError> {
        let Ok(turn) = self.msfs.turn_blocking(now);
        Ok(turn)
    }

    fn simulation(heard: &Self::Heard) -> Simulation {
        heard.simulation
    }

    fn is_paused(simulation: Simulation) -> bool {
        simulation == Simulation::Paused
    }

    /// A knob is no more on one display than on the other, and one of them may be dark. The second time the
    /// same value changes nothing.
    fn hands(heard: &Self::Heard) -> Vec<Hand> {
        let acts = heard.keys.iter().filter_map(act);
        let on_both = |act| softkeys::Display::ALL.map(|on| Hand { on, act });
        acts.flat_map(on_both).collect()
    }

    fn turn(&mut self, heard: &Self::Heard, pacer: &mut Pacer, events: &mut Events) -> Turn<Seen> {
        let (steps, clock_set) = heard.go_on(pacer, events);
        let record = heard.record.as_ref();
        let seen = record.and_then(|record| self.sensors.sense(record, pacer));
        Turn {
            steps,
            clock_set,
            seen: seen.map(Seen),
        }
    }

    fn tune(&mut self, tune: &Tune, now: Instant) -> Result<(), impl Display> {
        self.set_radio(tune, now)
    }

    fn squawk(&mut self, squawk: &Squawk, now: Instant) -> Result<(), impl Display> {
        self.set_transponder(squawk, now)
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
        keys: &[HEADING, ALTITUDE],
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
