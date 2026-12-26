// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The units of this flight deck, which go on together, a step at a time.
//!
//! So far the flight display has one. The other display is dark.

use avionics_base::readings::{Readings, UnitKind};
use avionics_base::step::{Clock, Event, Gate, HandedOver, Happening, OtherNumber, StepError};
use avionics_base::time::Time;

use crate::softkeys::{Display, SoftkeysError};
use crate::unit::{self, Act, FlightUnit};

/// From this voltage on a display works. Basis: assumed; no original that may be named here says it.
const LEAST_V: f64 = 9.0;

/// What a hand does, and on which display.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hand {
    /// The display whose bezel it is.
    pub on: Display,
    /// What it does.
    pub act: Act,
}

/// Why a step was not taken, or not wholly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum DeckError {
    /// Its instant does not follow the last one. Everything is as it was.
    #[error(transparent)]
    Step(#[from] StepError),
    /// What was handed over was measured before the last event. Everything is as it was.
    #[error(transparent)]
    HandedOver(#[from] OtherNumber),
    /// The step was taken, and there are no softkeys.
    #[error(transparent)]
    Softkeys(#[from] SoftkeysError),
}

/// The units. A copy goes on as the original does, so a host that takes a flight back keeps copies.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Deck {
    clock: Clock,
    gate: Gate,
    flight: Place,
    paused: bool,
}

/// Where a display is built in.
#[derive(Debug, Clone, PartialEq, Default)]
struct Place {
    /// None without power.
    unit: Option<FlightUnit>,
    steps: u64,
}

/// A display that has power.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Running<'a> {
    /// What it knows and shows.
    pub unit: &'a FlightUnit,
    /// How many steps the units in its place have taken. It goes on when one gets its power back. When
    /// it stands still and the deck is not [paused](Deck::is_paused), nothing works there and the picture
    /// is not to be believed.
    pub steps: u64,
}

impl Deck {
    /// Goes on to `now`: with what the units of the aircraft say, handed over since the last event, and with what the crew has done since the last
    /// step, the first of it first.
    ///
    /// A display without power forgets everything and begins anew when the power is back. What a hand
    /// does on it is lost.
    pub fn step(
        &mut self,
        now: Time,
        handed: HandedOver<&Readings<'_>>,
        hands: &[Hand],
    ) -> Result<(), DeckError> {
        let readings = self.gate.take(handed)?;
        self.clock.tick(now)?;
        self.paused = false;
        let display = unit::told(readings.displays, UnitKind::Display, 1, now);
        // Of a display whose supply nobody knows it is not known that it has none.
        if display
            .supply
            .valid()
            .is_some_and(|supply| supply.0 < LEAST_V)
        {
            self.flight.unit = None;
            return Ok(());
        }
        let place = &mut self.flight;
        let unit = place.unit.get_or_insert_with(|| FlightUnit::new(now));
        place.steps = place.steps.wrapping_add(1);
        let on_it = hands.iter().filter(|hand| hand.on == Display::Flight);
        unit.step(now, readings, on_it.map(|hand| hand.act))?;
        Ok(())
    }

    /// Hears that the simulation stands still. Nothing changes, and the pictures stay true, until the
    /// next step ends it.
    pub const fn pause(&mut self) {
        self.paused = true;
    }

    /// Whether the simulation stands still. A host tells whoever shows the pictures, who else takes a
    /// count of steps that stands still for a failure.
    #[must_use]
    pub const fn is_paused(&self) -> bool {
        self.paused
    }

    /// Hears of an event. What was measured before it is no longer taken.
    pub fn hear(&mut self, event: &Event) -> Result<(), OtherNumber> {
        self.gate.hear(event)?;
        if event.what == Happening::ClockSet {
            self.clock = Clock::new();
        }
        Ok(())
    }

    /// The display `which`, if it is there and has power.
    #[must_use]
    pub fn display(&self, which: Display) -> Option<Running<'_>> {
        let place = match which {
            Display::Flight => &self.flight,
            Display::MultiFunction => return None,
        };
        let steps = place.steps;
        place.unit.as_ref().map(|unit| Running { unit, steps })
    }
}

#[cfg(test)]
mod tests;
