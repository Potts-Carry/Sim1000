// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A made-up flight, for showing the deck where there is no simulator: the same turns and climbs again and again,
//! with a station to tune to and some waypoints and procedures around. Nobody can fly it by hand, but it follows the
//! autopilot while that is engaged. Its radios and its transponder do what the crew asks.

mod flight;
mod units;
mod world;

use std::convert::Infallible;
use std::fmt::Display;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use avionics_afcs::demand::ServoDemand;
use avionics_base::readings::Readings;
use avionics_base::step::{Events, Pacer};
use avionics_base::time::STEP;
use avionics_base::transponder::Squawk;
use avionics_base::tuning::{Listen, Tune};
use sim1000_cockpit::{Database, Observation, Turn};

use self::flight::Flight;
use self::units::{Said, Units};
use self::world::World;
use crate::flight::FlightError;
use crate::simulator::Simulator;

/// The waypoints around it, and the procedures of its airports.
pub(crate) fn database() -> Database {
    Database::new(World)
}

/// The aircraft of the demonstration.
#[derive(Debug)]
pub(crate) struct Aircraft {
    flight: Flight,
    units: Units,
    /// What a clock shows that began with this program, microseconds.
    clock: u64,
    /// When the last turn was; none before the first.
    turned: Option<Instant>,
}

/// Whether it has begun. It never pauses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Simulation {
    /// Not yet.
    Silent,
    /// It flies.
    Flies,
}

impl Aircraft {
    /// At the beginning of its flight, at the time that this computer has.
    pub(crate) fn new() -> Self {
        let since = SystemTime::now().duration_since(UNIX_EPOCH);
        Self {
            flight: Flight::new(),
            units: Units::new(since.unwrap_or_default()),
            clock: 0,
            turned: None,
        }
    }
}

impl Simulator for Aircraft {
    const NAME: &'static str = "the demonstration";
    const SILENT: Simulation = Simulation::Silent;
    type Simulation = Simulation;
    /// How long the turn took.
    type Heard = Duration;
    type Seen = Said;

    fn turn_blocking(&mut self, now: Instant) -> Result<Duration, FlightError> {
        // Nothing comes from outside that would keep the time, so a turn is as long as a step.
        let since = |now: Instant, turned| now.saturating_duration_since(turned);
        let gone = self.turned.map_or(STEP, |turned| since(now, turned));
        std::thread::sleep(STEP.saturating_sub(gone));
        let now = Instant::now();
        let turned = self.turned.replace(now);
        Ok(turned.map_or(STEP, |turned| since(now, turned)))
    }

    fn simulation(_: &Duration) -> Simulation {
        Simulation::Flies
    }

    fn is_paused(_: Simulation) -> bool {
        false
    }

    fn turn(&mut self, took: &Duration, pacer: &mut Pacer, _: &mut Events) -> Turn<Said> {
        let steps = pacer.frame(*took);
        self.flight.go_on(*took);
        // The time of the deck goes on by the whole microseconds of each turn. A clock that had the rest of them
        // too would be ahead of it by a little more with every turn, and the deck believes no unit that is ahead.
        let micros = u64::try_from(took.as_micros()).unwrap_or(u64::MAX);
        self.clock = self.clock.saturating_add(micros);
        let at = pacer.time_of(self.clock);
        Turn {
            steps,
            clock_set: None,
            is_new_flight: false,
            seen: at.map(|at| self.units.say(&self.flight, at)),
            changes: Vec::new(),
        }
    }

    fn tune(&mut self, tune: &Tune, _: Instant) -> Result<(), impl Display> {
        self.units.tune(tune);
        Ok::<(), Infallible>(())
    }

    fn listen(&mut self, listen: &Listen, _: Instant) -> Result<(), impl Display> {
        self.units.listen(listen);
        Ok::<(), Infallible>(())
    }

    const HAS_SERVOS: bool = true;

    fn fly(&mut self, demand: &ServoDemand, _: Instant) {
        self.flight.follow(demand.follow);
    }

    fn squawk(&mut self, squawk: &Squawk, _: Instant) -> Result<(), impl Display> {
        self.units.squawk(squawk, self.flight.clock());
        Ok::<(), Infallible>(())
    }
}

impl Observation for Said {
    fn readings(&self) -> Readings<'_> {
        self.readings()
    }
}

#[cfg(test)]
mod tests;
