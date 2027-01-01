// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the loop of the program needs of the simulator that it flies beside, whichever that is.

use std::fmt::{Debug, Display};
use std::time::Instant;

use avionics_afcs::demand::ServoDemand;
use avionics_base::step::{Events, Pacer};
use avionics_base::transponder::Squawk;
use avionics_base::tuning::{Listen, Tune};
use sim1000_cockpit::{Observation, Turn};

use crate::flight::FlightError;

/// A simulator with the sensors of the aircraft in it.
pub(crate) trait Simulator {
    /// Its name in the log.
    const NAME: &'static str;
    /// It has said nothing yet, or nothing for so long that nobody knows what it does.
    const SILENT: Self::Simulation;
    /// What the simulation does.
    type Simulation: Debug + Copy + PartialEq;
    /// What a turn of it brought.
    type Heard;
    /// What the sensors say.
    type Seen: Observation;

    /// Waits for what comes next, for a moment only.
    fn turn_blocking(&mut self, now: Instant) -> Result<Self::Heard, FlightError>;

    /// What the simulation does after what was `heard`.
    fn simulation(heard: &Self::Heard) -> Self::Simulation;

    /// Whether the simulation stands still because somebody wants it to.
    fn is_paused(simulation: Self::Simulation) -> bool;

    /// Whether nothing of a flight is told any more. What the sensors said last is not for the time that goes on
    /// from there.
    fn is_gone(simulation: Self::Simulation) -> bool {
        simulation == Self::SILENT
    }

    /// Turns what was `heard` into a turn of the deck.
    fn turn(
        &mut self,
        heard: &Self::Heard,
        pacer: &mut Pacer,
        events: &mut Events,
    ) -> Turn<Self::Seen>;

    /// Tunes a radio, or says why it does not.
    fn tune(&mut self, tune: &Tune, now: Instant) -> Result<(), impl Display>;

    /// Sets how the crew listens to a radio, or says why it does not.
    fn listen(&mut self, listen: &Listen, now: Instant) -> Result<(), impl Display>;

    /// Whether [`fly`](Self::fly) moves its servos.
    const HAS_SERVOS: bool;

    /// Has the servos do this until it is called again.
    fn fly(&mut self, demand: &ServoDemand, now: Instant);

    /// Sets the transponder, or says why it does not.
    fn squawk(&mut self, squawk: &Squawk, now: Instant) -> Result<(), impl Display>;
}
