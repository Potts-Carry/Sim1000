// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What a host gives the deck before its first step, and what of that it keeps for the next start.

use std::time::Duration;

use avionics_weather::Weather;
use sim1000_avionics::checklists::Checklists;
use sim1000_avionics::deck::Almanac;
use sim1000_avionics::faults::Faults;
use sim1000_avionics::flight_display::HeightUnit;
use sim1000_avionics::setup::Setup;
use sim1000_avionics::setup::profiles::{CrewProfiles, ProfileCard};
use sim1000_avionics::stored_plans::StoredPlans;
use sim1000_avionics::user_points::UserPoints;

use super::{Beside, Observation};
use crate::database::Database;
use crate::traffic::TrafficInput;

impl<O: Observation> Beside<O> {
    /// The same with this navigation database.
    #[must_use]
    pub fn with_database(mut self, database: Database) -> Self {
        self.database = database;
        self
    }

    /// The same with these checklists. None: there is a file for them, and it cannot be used.
    #[must_use]
    pub fn with_checklists(mut self, checklists: Option<Box<Checklists>>) -> Self {
        self.has_bad_checklists = checklists.is_none();
        self.checklists = checklists;
        self
    }

    /// The same with what tells what the satellites will give at another place and time.
    #[must_use]
    pub const fn with_almanac(mut self, almanac: Almanac) -> Self {
        self.almanac = Some(almanac);
        self
    }

    /// The same with this optional traffic receiver feed.
    #[must_use]
    pub fn with_traffic(mut self, traffic: Option<TrafficInput>) -> Self {
        self.traffic = traffic;
        self
    }

    /// Replaces the optional traffic receiver feed used on subsequent steps.
    pub fn set_traffic(&mut self, traffic: Option<TrafficInput>) {
        self.traffic = traffic;
    }

    /// The current optional traffic receiver feed.
    #[must_use]
    pub const fn traffic(&self) -> Option<&TrafficInput> {
        self.traffic.as_ref()
    }

    /// The same with this optional FIS-B data-link weather payload for map rendering.
    #[must_use]
    pub fn with_weather(mut self, weather: Option<Weather>) -> Self {
        self.weather = weather.map(Box::new);
        self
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

    /// The same with these waypoints of the crew.
    #[must_use]
    pub fn with_user_points(mut self, points: &UserPoints) -> Self {
        self.deck.take_user_points(points);
        self
    }

    /// The same with what the crew has set on the pages for that.
    #[must_use]
    pub const fn with_setup(mut self, setup: Setup) -> Self {
        self.deck.take_setup(setup);
        self
    }

    /// The same with these profiles of the crew.
    #[must_use]
    pub fn with_crew_profiles(mut self, profiles: &CrewProfiles) -> Self {
        self.deck.take_crew_profiles(profiles);
        self
    }

    /// The same with this card for importing and exporting crew profiles.
    #[must_use]
    pub fn with_profile_card(mut self, card: Option<Box<dyn ProfileCard + Send>>) -> Self {
        self.profile_card = card;
        self
    }

    /// The same with this installation unit for altitude and vertical speed.
    #[must_use]
    pub fn with_height_unit(mut self, unit: HeightUnit) -> Self {
        self.deck.set_height_unit(unit);
        self
    }

    /// The same with units that report these faults of themselves.
    #[must_use]
    pub const fn with_faults(mut self, faults: Faults) -> Self {
        self.deck.take_faults(faults);
        self
    }

    /// The waypoints of the crew.
    #[must_use]
    pub const fn user_points(&self) -> &UserPoints {
        self.deck.user_points()
    }

    /// The flight plans that the crew has stored. None: this system has no room for them.
    pub fn stored_plans(&mut self) -> Option<&mut StoredPlans> {
        self.stored.as_deref_mut()
    }

    /// What the crew has set on the pages for that.
    #[must_use]
    pub const fn setup(&self) -> &Setup {
        self.deck.setup()
    }

    /// The profiles of the crew.
    #[must_use]
    pub const fn crew_profiles(&self) -> &CrewProfiles {
        self.deck.crew_profiles()
    }

    /// How long the engine has been in service.
    #[must_use]
    pub const fn engine_in_service(&self) -> Duration {
        self.deck.engine_in_service()
    }
}
