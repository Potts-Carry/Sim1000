// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What a host gives a deck with the aircraft that it is in, and what it keeps of it from one flight to the next.

use core::time::Duration;

use super::{AudioPanel, Clock, Counted, Coupled, Deck, Gate, Place, Reversion, Tuning};
use crate::faults::Faults;
use crate::flight_display::HeightUnit;
use crate::flight_plan::{Turns, Variation};
use crate::setup::profiles::CrewProfiles;
use crate::setup::{Backlights, Setup};
use crate::unit::FlightUnit;
use crate::user_points::UserPoints;

impl Default for Deck {
    fn default() -> Self {
        Self::new()
    }
}

impl Deck {
    /// A new deck whose displays are dark until the first step.
    #[must_use]
    pub fn new() -> Self {
        Self {
            counted: Counted::default(),
            clock: Clock::default(),
            gate: Gate::default(),
            flight: Place::default(),
            multi_function: Place::default(),
            reversion: Reversion::default(),
            tuning: Tuning::default(),
            audio: AudioPanel::default(),
            coupled: Coupled::default(),
            paused: false,
            is_fresh: false,
            last: None,
        }
    }

    /// Sets the installation unit for altitude and vertical speed. Applies immediately if powered and
    /// persists across flight display power cycles.
    pub fn set_height_unit(&mut self, unit: HeightUnit) {
        self.counted.height_unit = unit;
        for flight in self.flight_units() {
            flight.set_height_unit(unit);
        }
    }

    /// Every unit that shows the flight instruments.
    pub(super) fn flight_units(&mut self) -> impl Iterator<Item = &mut FlightUnit> {
        let left = self.flight.unit.as_mut();
        left.into_iter().chain(self.multi_function.flight_mut())
    }

    /// The installation unit for altitude and vertical speed.
    #[must_use]
    pub const fn height_unit(&self) -> HeightUnit {
        self.counted.height_unit
    }

    /// Puts it into an aircraft whose engine has been in service for so long. The default has a new one.
    pub const fn set_engine_in_service(&mut self, in_service: Duration) {
        self.counted.in_service = in_service;
    }

    /// Lets it know by this how far magnetic north is from true north at any place. Without it no leg of the
    /// flight plan has a course.
    pub const fn set_variation(&mut self, variation: Variation) {
        self.counted.plan.variation = variation;
    }

    /// Puts it into an aircraft that turns so from one leg to the next. The default is [`Turns::USUAL`].
    pub const fn set_turns(&mut self, turns: Turns) {
        self.counted.plan.turns = turns;
    }

    /// How far magnetic north is from true north, by what the host has given.
    #[must_use]
    pub const fn variation(&self) -> Variation {
        self.counted.plan.variation
    }

    /// Gives it these waypoints of the crew in place of its own. The temporary ones among them went with the
    /// power.
    pub fn take_user_points(&mut self, points: &UserPoints) {
        self.counted.points.clone_from(points);
        self.counted.points.lose_power();
    }

    /// The waypoints of the crew. A host keeps those that are not temporary from one flight to the next.
    #[must_use]
    pub const fn user_points(&self) -> &UserPoints {
        &self.counted.points
    }

    /// Gives it what the crew has set on the pages for that, in place of its own. What says that the altimeter shows
    /// heights above a field stays its own, because its altimeter setting does, and so does the light of the displays.
    pub const fn take_setup(&mut self, setup: Setup) {
        let Setup {
            qfe, backlights, ..
        } = self.counted.setup;
        self.counted.setup = Setup {
            qfe,
            backlights,
            ..setup
        };
    }

    /// Gives it the light of the displays that the crew has set on another deck of the same program.
    pub const fn take_backlights(&mut self, backlights: Backlights) {
        self.counted.setup.backlights = backlights;
    }

    /// What the crew has set on the pages for that. A host keeps it from one flight to the next.
    #[must_use]
    pub const fn setup(&self) -> &Setup {
        &self.counted.setup
    }

    /// Gives it these profiles of the crew in place of its own. What is [set](Self::take_setup) is what the active one
    /// of them has.
    pub fn take_crew_profiles(&mut self, profiles: &CrewProfiles) {
        self.counted.profiles.clone_from(profiles);
    }

    /// The profiles of the crew. A host keeps them together with what is [set](Self::setup).
    #[must_use]
    pub const fn crew_profiles(&self) -> &CrewProfiles {
        &self.counted.profiles
    }

    /// Takes what the units report of themselves from now on: whoever hands over the readings knows it. It stays
    /// until something else is reported, also over a loss of power, and with a new flight.
    pub const fn take_faults(&mut self, faults: Faults) {
        self.counted.faults = faults;
    }

    /// How long the engine has been in service. A host keeps it from one flight to the next.
    #[must_use]
    pub const fn engine_in_service(&self) -> Duration {
        self.counted.in_service
    }
}
