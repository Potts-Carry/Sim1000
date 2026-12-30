// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the deck goes on with after the hands, once a step: the instruments, and the autopilot that reads them.

use avionics_afcs::demand::ServoDemand;
use avionics_afcs::inputs::Displays;
use avionics_afcs::installation::CheckedInstallation;
use avionics_base::navdata::NavDb;
use avionics_base::readings::Readings;
use avionics_base::step::Tick;

use super::{Deck, DeckError, Given};
use crate::autopilot::{Autopilot, Coupled};
use crate::engine_strip::Counted;
use crate::tuning::Tuning;

impl Deck {
    /// Puts it into an aircraft with this autopilot, which is as it is when it has just been given power. The default
    /// is one without: the keys for it do nothing.
    pub fn install_autopilot(&mut self, of: CheckedInstallation) {
        self.coupled.install(of);
    }

    /// Another autopilot has flown the aircraft and lets go: this one is to go on, at the altitude that the aircraft has
    /// and along the course that is selected, where there is one. Whether it flies now: before the test of its servos
    /// is over, for one, it does not, and then only the pilot does. It is asked between two steps, with the `readings`
    /// and the `database` of the last one.
    pub fn fly_on(&mut self, readings: &Readings<'_>, database: &dyn NavDb) -> bool {
        let given = self.last.map(|now| Given {
            now,
            readings,
            database,
        });
        given.is_some_and(|given| self.coupled.fly_on(given, (&self.counted, &self.tuning)))
    }

    /// What the servos of the autopilot are to do until the next step. None: the aircraft has none.
    #[must_use]
    pub fn servo_demand(&self) -> Option<ServoDemand> {
        self.coupled.demand()
    }
}

impl Counted {
    /// Goes on with what both displays show, while one of them has power.
    pub(super) fn follow(
        &mut self,
        tick: &Tick,
        given: Given<'_>,
        (tuning, is_in_reversion): (&Tuning, bool),
    ) -> Result<(), DeckError> {
        let Given { now, readings, .. } = given;
        self.follow_instruments(now, readings);
        self.instruments.follow(tick, readings);
        let down = self.lead_down(now, readings, is_in_reversion);
        self.name_facility(given, tuning);
        let strip = self.read_strip(now, readings);
        down?;
        Ok(strip?)
    }
}

impl Coupled {
    /// Goes on with the autopilot, which has power also while no display has, and with what is shown of it.
    pub(super) fn fly(
        &mut self,
        tick: &Tick,
        given: Given<'_>,
        (counted, tuning): (&mut Counted, &Tuning),
        displays: Displays,
    ) -> Result<(), DeckError> {
        let went = self.step(tick, given, (&mut *counted, tuning), displays);
        counted.protections = self.protections();
        let shown = self.shown();
        let instruments = &mut counted.instruments;
        let is_unusual = instruments.is_unusual;
        let shown = shown.map(|shown| Autopilot::of(&shown, given.now, is_unusual));
        instruments.autopilot = shown.unwrap_or_default();
        Ok(went?)
    }
}
