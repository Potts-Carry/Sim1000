// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A copy of what the deck counts, for a flight that is taken up again from an earlier instant.

use super::Counted;

impl Counted {
    /// Makes it a copy of `source`, whose large parts are written where they lie.
    pub(crate) fn copy_from(&mut self, source: &Self) {
        let Self {
            in_service,
            fuel,
            utility,
            points,
            recent,
            setup,
            augmentation,
            profiles,
            plan,
            vertical,
            can_store,
            crew,
            faults,
            instruments,
            strip,
            transponder,
            height_unit,
            maps,
            protections,
            airspaces,
            traffic,
            terrain,
        } = source;
        self.in_service = *in_service;
        self.fuel = *fuel;
        self.utility.clone_from(utility);
        self.points.clone_from(points);
        self.recent = *recent;
        self.setup = *setup;
        self.augmentation = *augmentation;
        self.profiles.clone_from(profiles);
        self.plan.clone_from(plan);
        self.vertical = *vertical;
        self.can_store = *can_store;
        self.crew = *crew;
        self.faults = *faults;
        self.instruments = *instruments;
        self.strip = *strip;
        self.transponder = *transponder;
        self.height_unit = *height_unit;
        self.maps = *maps;
        self.protections = *protections;
        self.airspaces.clone_from(airspaces);
        self.traffic.clone_from(traffic);
        self.terrain.clone_from(terrain);
    }
}
