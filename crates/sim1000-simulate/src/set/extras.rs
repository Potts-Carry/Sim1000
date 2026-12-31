// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Optional host-supplied inputs on [`Set`] and [`Lasting`].

use avionics_weather::Weather;
use sim_avionics_bay::Ground;
use sim1000_avionics::flight_display::standby::StandbyUnit;
use sim1000_avionics::setup::profiles::ProfileCard;
use sim1000_cockpit::{LoggedLine, TrafficInput};

use super::{Lasting, Set};

impl Lasting {
    /// Marks whether a flight-log card is present for sets created by this maker.
    pub(crate) fn set_card(&self, is_there: bool) {
        self.has_card.set(is_there);
    }

    /// Sets the crew profile card shared by sets created by this maker.
    pub(crate) fn set_profile_card(&self, card: Option<Box<dyn ProfileCard + Send>>) {
        *self.profile_card.borrow_mut() = card;
    }
}

impl Set {
    /// Replaces the optional traffic receiver feed used on subsequent steps.
    pub fn set_traffic(&mut self, traffic: Option<TrafficInput>) {
        self.traffic = traffic;
    }

    /// The current optional traffic receiver feed.
    #[must_use]
    pub const fn traffic(&self) -> Option<&TrafficInput> {
        self.traffic.as_ref()
    }

    /// Replaces the optional FIS-B data-link weather payload used when rendering maps.
    pub fn set_weather(&mut self, weather: Option<Weather>) {
        self.weather = weather.map(Box::new);
    }

    /// The current optional FIS-B data-link weather payload.
    #[must_use]
    pub fn weather(&self) -> Option<&Weather> {
        self.weather.as_deref()
    }

    /// Reports whether a flight-log card is inserted.
    #[must_use]
    pub fn has_card(&self) -> bool {
        self.shared.kept.has_card.get()
    }

    /// Inserts or removes the flight-log card. Hosts drain lines with [`Self::logged`].
    pub fn put_card(&self, is_there: bool) {
        self.shared.kept.set_card(is_there);
    }

    /// Drains pending flight-log lines recorded while a card was inserted.
    pub fn logged(&self) -> Vec<LoggedLine> {
        self.shared.kept.logged.borrow_mut().take().collect()
    }

    /// Replaces the optional standalone standby instrument state.
    pub fn set_standby(&mut self, unit: Option<StandbyUnit>) {
        self.standby = unit.map(Box::new);
    }

    #[cfg(test)]
    pub(crate) fn deck_take_setup(&mut self, setup: sim1000_avionics::setup::Setup) {
        self.deck.take_setup(setup);
    }

    /// Attaches the simulator's live terrain elevation source for `NavDb::terrain_ft`.
    #[must_use]
    pub fn with_ground(mut self, ground: Ground) -> Self {
        self.ground = Some(ground);
        self
    }

    /// Borrows the optional standalone standby instrument state.
    #[must_use]
    pub fn standby(&self) -> Option<&StandbyUnit> {
        self.standby.as_deref()
    }

    /// Borrows the optional standalone standby instrument state mutably.
    pub fn standby_mut(&mut self) -> Option<&mut StandbyUnit> {
        self.standby.as_deref_mut()
    }
}
