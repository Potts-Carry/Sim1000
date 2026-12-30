// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What runs in each display, and what its screen shows.
//!
//! The flight unit shows the flight instruments, and any display can have one. In the second display it takes the
//! place of the pages in reversion. They rest behind it and are there as they were when it ends. Basis of that:
//! assumed, requirement SYS-452.

use avionics_base::time::Time;

use super::{DeckError, Given, Hand, Lent, Running};
use crate::engine_strip::Counted;
use crate::multi_function_unit::MultiFunctionUnit;
use crate::reversion::Mode;
use crate::setup::Lit;
use crate::softkeys::Display;
use crate::tuning::Tuning;
use crate::unit::{FlightStep, FlightUnit};

/// What the screen of a display shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Screen<'a> {
    /// The flight instruments, and in reversion the engine strip beside them.
    Flight(Running<'a, FlightUnit>),
    /// The pages of the multi-function display.
    Pages(Running<'a, MultiFunctionUnit>),
}

impl Screen<'_> {
    /// How many steps the units of this display have taken, whatever they show. See [`Running::steps`].
    #[must_use]
    pub const fn steps(&self) -> u64 {
        match self {
            Self::Flight(running) => running.steps,
            Self::Pages(running) => running.steps,
        }
    }
}

/// The units of the second display.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Second {
    pages: MultiFunctionUnit,
    /// It is there in reversion alone, and begins it with its first level and without a window.
    flight: Option<FlightUnit>,
}

impl Second {
    pub(super) fn new(now: Time) -> Self {
        Self {
            pages: MultiFunctionUnit::new(now),
            flight: None,
        }
    }

    /// The flight unit in reversion.
    pub(super) const fn flight(&self) -> Option<&FlightUnit> {
        self.flight.as_ref()
    }

    pub(super) const fn flight_mut(&mut self) -> Option<&mut FlightUnit> {
        self.flight.as_mut()
    }

    /// The unit with the pages, whether they are shown or not.
    pub(super) const fn pages(&self) -> &MultiFunctionUnit {
        &self.pages
    }

    pub(super) const fn pages_mut(&mut self) -> &mut MultiFunctionUnit {
        &mut self.pages
    }

    /// Begins a step with the unit whose turn it is.
    pub(super) fn begin(&mut self, now: Time, counted: &mut Counted, mode: Mode) -> InStep<'_> {
        if mode.is_on {
            // The key that is held is let go behind the instruments, where nobody hears of it.
            self.pages.let_go();
            let unit = self.flight.get_or_insert_with(|| FlightUnit::new(now));
            InStep::flight(unit, now, counted, (Display::MultiFunction, mode))
        } else {
            self.flight = None;
            let went = self.pages.begin_step(now, counted.setup.pages);
            InStep {
                unit: Unit::Pages(&mut self.pages, went),
                which: Display::MultiFunction,
                has_turned: mode.has_turned,
            }
        }
    }
}

/// The unit of a display between the beginning and the end of a step.
pub(super) struct InStep<'a> {
    unit: Unit<'a>,
    /// The display that it is.
    which: Display,
    /// The display shows something else than in the step before. Nobody has seen that yet, so no hand is meant for it.
    has_turned: bool,
}

/// The unit whose turn it is.
enum Unit<'a> {
    Flight(&'a mut FlightUnit, FlightStep),
    Pages(&'a mut MultiFunctionUnit, Result<(), DeckError>),
}

impl<'a> InStep<'a> {
    pub(super) fn flight(
        unit: &'a mut FlightUnit,
        now: Time,
        counted: &mut Counted,
        (which, mode): (Display, Mode),
    ) -> Self {
        let step = unit.begin_step(now, counted, mode.is_on);
        Self {
            unit: Unit::Flight(unit, step),
            which,
            has_turned: mode.has_turned,
        }
    }

    /// Does what a hand does on the bezel of this display, and tunes what it takes over from a window.
    pub(super) fn work(
        &mut self,
        hand: &Hand,
        given: Given<'_>,
        counted: &mut Counted,
        tuning: &mut Tuning,
        lent: Lent<'_>,
    ) {
        if self.has_turned {
            return;
        }
        match &mut self.unit {
            Unit::Flight(unit, step) => {
                unit.work_one(hand.act, given, counted, step);
                unit.store_plan(counted, lent.stored);
                tuning.go_by(counted.instruments.source());
                if let Some(khz) = unit.take_frequency() {
                    tuning.load_standby(khz, given.now);
                }
            }
            Unit::Pages(unit, went) => {
                *went = went.and(unit.work_one(hand.act, given, counted, lent));
                if let Some((window, place)) = unit.take_loaded() {
                    tuning.load((window.kind, window.khz), place, given.now);
                }
            }
        }
    }

    /// Ends the step: the display shows what has come of it.
    pub(super) fn finish(
        self,
        given: Given<'_>,
        counted: &mut Counted,
        tuning: &Tuning,
        mut lent: Lent<'_>,
    ) -> Result<(), DeckError> {
        let Given { now, readings, .. } = given;
        // After the hands of both displays.
        let lights = &counted.setup.backlights;
        let intensity = lights.intensity(self.which, Lit::Screen);
        match self.unit {
            Unit::Flight(unit, step) => {
                let went = unit.finish_step(now, readings, counted, step);
                unit.show_plan(given, counted);
                unit.show_map(given, counted, lent);
                unit.tune(tuning);
                unit.light(intensity);
                went
            }
            Unit::Pages(unit, went) => {
                let went = went.and(unit.show_checklists(lent.checklists, now));
                let went = went.and(unit.show_catalogue(given, counted, lent.again().stored));
                unit.foresee(given, counted, lent.almanac);
                let went = unit.finish_step(now, readings, counted, went);
                unit.show_plan(given, counted);
                unit.show_map(given, counted, lent);
                unit.tune(tuning);
                unit.light(intensity);
                went
            }
        }
    }
}
