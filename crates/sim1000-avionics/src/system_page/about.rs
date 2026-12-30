// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the pages tell how old it is, and what they call it.

use avionics_base::navdata::Holds;

use super::TYPE;

/// What is aboard and has to be good on the day of the flight, and what else the page of the start has a line for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum About {
    /// The aircraft and the program.
    Aircraft,
    /// The checklists.
    Checklists,
    /// The land on the maps.
    Basemap,
    /// The taxiways of the airports.
    Taxiways,
    /// The heights of the ground.
    Terrain,
    /// The obstacles.
    Obstacles,
    /// The waypoints and the procedures.
    Navigation,
    /// The directory of the airports.
    Directory,
    /// The charts of the airports.
    TerminalCharts,
    /// The charts that lie beneath the maps.
    Charts,
    /// The settings of the crew.
    Crew,
}

impl About {
    /// All, in the order of the lines. Basis: 02177-03b#fig-8-72, with one line for all charts of the airports.
    pub const ALL: [Self; 11] = [
        Self::Aircraft,
        Self::Checklists,
        Self::Basemap,
        Self::Taxiways,
        Self::Terrain,
        Self::Obstacles,
        Self::Navigation,
        Self::Directory,
        Self::TerminalCharts,
        Self::Charts,
        Self::Crew,
    ];

    /// What stands above what is said of it. Basis: 02177-03b#fig-8-72, and for what has the name of a product there
    /// assumed, requirement DBM-084.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::Aircraft => TYPE,
            Self::Checklists => "Checklist File:",
            Self::Basemap => "Basemap Land:",
            Self::Taxiways => "Taxiway Data:",
            Self::Terrain => "Terrain Data:",
            Self::Obstacles => "Obstacle Data:",
            Self::Navigation => "Navigation Data:",
            Self::Directory => "Apt Directory:",
            Self::TerminalCharts => "Terminal Charts:",
            Self::Charts => "IFR/VFR charts:",
            Self::Crew => "Crew Profile:",
        }
    }

    /// What it is called in the list of the databases. Basis: figure B-1 of
    /// 02177-03b#updating-databases-with-sd-card-or-wireless-transceiver-card, and for what has the name of a product
    /// there assumed, requirement DBM-086.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Aircraft => "Aircraft",
            Self::Checklists => "Checklist",
            Self::Basemap => "Basemap Land",
            Self::Taxiways => "Taxiways",
            Self::Terrain => "Terrain",
            Self::Obstacles => "Obstacle",
            Self::Navigation => "Navigation",
            Self::Directory => "Airport Directory",
            Self::TerminalCharts => "Terminal Charts",
            Self::Charts => "IFR/VFR Charts",
            Self::Crew => "Crew Profile",
        }
    }

    /// What the database of it holds. None: it has none, or none that the aircraft can have yet.
    pub(crate) const fn holds(self) -> Option<Holds> {
        Some(match self {
            Self::Taxiways => Holds::Taxiways,
            Self::Terrain => Holds::Terrain,
            Self::Obstacles => Holds::Obstacles,
            Self::Navigation => Holds::Navigation,
            Self::Directory => Holds::Directory,
            Self::TerminalCharts => Holds::TerminalCharts,
            Self::Charts => Holds::Charts,
            Self::Aircraft | Self::Checklists | Self::Basemap | Self::Crew => return None,
        })
    }
}
