// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew sets once for the maps of both displays, and a host keeps.

use serde::{Deserialize, Serialize};

use super::{AutoZoomSetup, MapRange, Symbols, VectorSetup};
use crate::flight_display::svt::SvtPrefs;
use crate::terrain::TerrainPrefs;
use crate::traffic::TrafficPrefs;
use crate::vertical_navigation::{Constraint, ConstraintKind};
use crate::weather::WeatherPrefs;

/// Which way is up on a map.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Orientation {
    /// North.
    #[default]
    North,
    /// The way of the aircraft over the ground.
    Track,
    /// Its nose.
    Heading,
}

impl Orientation {
    /// All of them, in the order of the list from which the crew chooses.
    pub(super) const ALL: [Self; 3] = [Self::North, Self::Track, Self::Heading];

    /// What the map says of it.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::North => "NORTH UP",
            Self::Track => "TRK UP",
            Self::Heading => "HDG UP",
        }
    }

    /// What the window with the settings says of it.
    pub(super) const fn word(self) -> &'static str {
        match self {
            Self::North => "North up",
            Self::Track => "Track up",
            Self::Heading => "HDG up",
        }
    }
}

/// The range from which on north is up, whatever else is set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct NorthUpAbove {
    /// Whether there is one.
    pub is_on: bool,
    /// It, which stays while it is off.
    pub range: MapRange,
}

impl Default for NorthUpAbove {
    fn default() -> Self {
        Self {
            is_on: false,
            range: MapRange::LARGEST,
        }
    }
}

/// Which altitudes stand beside the points of the flight plan on a map.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Callouts {
    /// None.
    #[default]
    Hidden,
    /// Those that the crew has given.
    Own,
    /// Those that are published too.
    All,
}

impl Callouts {
    /// Whether this one is among them.
    #[must_use]
    pub fn has(self, constraint: &Constraint) -> bool {
        match self {
            Self::Hidden => false,
            Self::Own => constraint.kind == ConstraintKind::Own,
            Self::All => true,
        }
    }
}

/// What the crew sets for them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CalloutSetup {
    /// They are there.
    pub is_on: bool,
    /// Up to this range of the map.
    pub longest: MapRange,
    /// Also those that the crew has not given.
    pub has_all: bool,
}

impl Default for CalloutSetup {
    fn default() -> Self {
        Self {
            is_on: true,
            longest: MapRange::LARGEST,
            has_all: false,
        }
    }
}

impl CalloutSetup {
    /// Those on a map with this range.
    pub(super) fn at(self, range: MapRange) -> Callouts {
        match (self.is_on && range <= self.longest, self.has_all) {
            (false, _) => Callouts::Hidden,
            (true, false) => Callouts::Own,
            (true, true) => Callouts::All,
        }
    }
}

/// What the crew sets for every map.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MapSetup {
    /// Which way is up.
    pub orientation: Orientation,
    /// From which range on it is north all the same.
    pub north_up_above: NorthUpAbove,
    /// The ranges that the maps choose.
    pub auto_zoom: AutoZoomSetup,
    /// The missed approach lies on the map before it is flown.
    pub missed_approach: bool,
    /// The symbols on it.
    pub symbols: Symbols,
    /// The altitudes beside the points of the flight plan.
    pub callouts: CalloutSetup,
    /// Traffic overlay and display preferences.
    pub traffic: TrafficPrefs,
    /// Terrain overlay and alerting preferences.
    pub terrain: TerrainPrefs,
    /// The data-link weather overlays selected by the crew.
    pub weather: WeatherPrefs,
    /// What looks ahead of the aircraft.
    pub vectors: VectorSetup,
    /// Synthetic vision feature preferences kept across power cycles (`SVT-014`).
    pub svt: SvtPrefs,
}

impl Default for MapSetup {
    fn default() -> Self {
        Self {
            orientation: Orientation::North,
            north_up_above: NorthUpAbove::default(),
            auto_zoom: AutoZoomSetup::default(),
            missed_approach: true,
            symbols: Symbols::default(),
            callouts: CalloutSetup::default(),
            traffic: TrafficPrefs::default(),
            terrain: TerrainPrefs::default(),
            weather: WeatherPrefs::default(),
            vectors: VectorSetup::default(),
            svt: SvtPrefs::default(),
        }
    }
}

impl MapSetup {
    /// The way that is up at this range.
    pub(super) fn orientation_at(self, range: MapRange) -> Orientation {
        let above = self.north_up_above;
        if above.is_on && range >= above.range {
            Orientation::North
        } else {
            self.orientation
        }
    }
}
