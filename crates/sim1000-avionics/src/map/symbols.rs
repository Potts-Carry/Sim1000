// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The kinds of symbols that the crew can take from the maps, each with the longest range at which it is there:
//! 02177-03b#tab-5-2, 02177-03b#tab-5-3 and 02177-03b#tab-5-5.

use serde::{Deserialize, Serialize};

use super::{Detail, MapRange};

/// A kind of symbol.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SymbolKind {
    /// An airport with a runway of 8100 feet or more.
    LargeAirport,
    /// One with a runway of 5000 feet or more, or with a control tower.
    MediumAirport,
    /// Any other airport.
    SmallAirport,
    /// An intersection.
    Intersection,
    /// A non-directional beacon.
    Beacon,
    /// A station that tells a direction, a distance or both.
    Station,
    /// A visual reporting point.
    VisualPoint,
    /// A waypoint of the crew.
    UserWaypoint,
    /// The line that prolongs a runway of an airport in the flight plan.
    RunwayExtension,
    /// An airway below 18 000 feet.
    LowAirway,
    /// An airway above that.
    HighAirway,
}

impl SymbolKind {
    /// The longest range that can be set for it.
    pub(super) const fn most(self) -> MapRange {
        match self {
            Self::LargeAirport | Self::UserWaypoint => MapRange::LARGEST,
            Self::MediumAirport => MapRange::NM_400,
            Self::SmallAirport | Self::RunwayExtension => MapRange::NM_150,
            Self::Intersection | Self::VisualPoint => MapRange::NM_40,
            Self::Beacon => MapRange::NM_50,
            Self::Station => MapRange::NM_250,
            Self::LowAirway | Self::HighAirway => MapRange::NM_100,
        }
    }

    /// Whether it is still there at this level of detail: 02177-03b#tab-5-6. What that does not name stays.
    const fn is_in(self, detail: Detail) -> bool {
        match self {
            Self::LargeAirport | Self::MediumAirport | Self::SmallAirport => {
                !matches!(detail, Detail::One)
            }
            Self::LowAirway | Self::HighAirway | Self::RunwayExtension => true,
            _ => matches!(detail, Detail::All | Detail::Three),
        }
    }
}

/// Whether symbols of a kind are on the maps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Symbol {
    /// They are there.
    pub is_on: bool,
    /// Up to this range of the map.
    pub longest: MapRange,
}

const fn upto(longest: MapRange) -> Symbol {
    Symbol {
        is_on: true,
        longest,
    }
}

/// One that is not there before the crew wants it: requirement MAP-269.
const fn off(longest: MapRange) -> Symbol {
    Symbol {
        is_on: false,
        longest,
    }
}

/// Those of every kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Symbols {
    /// Large airports.
    pub large_airport: Symbol,
    /// Medium airports.
    pub medium_airport: Symbol,
    /// Small airports.
    pub small_airport: Symbol,
    /// Intersections.
    pub intersection: Symbol,
    /// Non-directional beacons.
    pub beacon: Symbol,
    /// Stations that tell a direction, a distance or both.
    pub station: Symbol,
    /// The compass rose round such a station.
    pub compass_rose: bool,
    /// Visual reporting points.
    pub visual_point: Symbol,
    /// Waypoints of the crew.
    pub user_waypoint: Symbol,
    /// The lines that prolong the runways of the airports in the flight plan.
    pub runway_extension: Symbol,
    /// Low airways.
    pub low_airway: Symbol,
    /// High airways.
    pub high_airway: Symbol,
}

impl Default for Symbols {
    fn default() -> Self {
        Self {
            large_airport: upto(MapRange::NM_100),
            medium_airport: upto(MapRange::NM_50),
            small_airport: upto(MapRange::FIRST),
            intersection: off(MapRange::FIRST),
            beacon: upto(MapRange::FIRST),
            station: upto(MapRange::NM_50),
            compass_rose: true,
            visual_point: upto(MapRange::FIRST),
            user_waypoint: upto(MapRange::FIRST),
            runway_extension: off(MapRange::NM_7_5),
            low_airway: off(MapRange::NM_50),
            high_airway: off(MapRange::NM_50),
        }
    }
}

impl Symbols {
    pub(super) const fn of(&self, kind: SymbolKind) -> Symbol {
        match kind {
            SymbolKind::LargeAirport => self.large_airport,
            SymbolKind::MediumAirport => self.medium_airport,
            SymbolKind::SmallAirport => self.small_airport,
            SymbolKind::Intersection => self.intersection,
            SymbolKind::Beacon => self.beacon,
            SymbolKind::Station => self.station,
            SymbolKind::VisualPoint => self.visual_point,
            SymbolKind::UserWaypoint => self.user_waypoint,
            SymbolKind::RunwayExtension => self.runway_extension,
            SymbolKind::LowAirway => self.low_airway,
            SymbolKind::HighAirway => self.high_airway,
        }
    }

    pub(super) const fn of_mut(&mut self, kind: SymbolKind) -> &mut Symbol {
        match kind {
            SymbolKind::LargeAirport => &mut self.large_airport,
            SymbolKind::MediumAirport => &mut self.medium_airport,
            SymbolKind::SmallAirport => &mut self.small_airport,
            SymbolKind::Intersection => &mut self.intersection,
            SymbolKind::Beacon => &mut self.beacon,
            SymbolKind::Station => &mut self.station,
            SymbolKind::VisualPoint => &mut self.visual_point,
            SymbolKind::UserWaypoint => &mut self.user_waypoint,
            SymbolKind::RunwayExtension => &mut self.runway_extension,
            SymbolKind::LowAirway => &mut self.low_airway,
            SymbolKind::HighAirway => &mut self.high_airway,
        }
    }

    /// Whether symbols of this kind are on a map with this range and detail.
    pub(super) fn has(&self, kind: SymbolKind, range: MapRange, detail: Detail) -> bool {
        let its = self.of(kind);
        its.is_on && range <= its.longest && kind.is_in(detail)
    }

    /// Which airways there are, as the softkey says it.
    pub(crate) const fn airways(&self) -> &'static str {
        match (self.low_airway.is_on, self.high_airway.is_on) {
            (false, false) => "Off",
            (true, true) => "On",
            (true, false) => "LO",
            (false, true) => "HI",
        }
    }

    /// Presses the softkey for the airways: first both are there, then the low ones, then the high ones, then none.
    pub(crate) const fn turn_airways(&mut self) {
        let (low, high) = match (self.low_airway.is_on, self.high_airway.is_on) {
            (false, false) => (true, true),
            (true, true) => (true, false),
            (true, false) => (false, true),
            (false, true) => (false, false),
        };
        self.low_airway.is_on = low;
        self.high_airway.is_on = high;
    }
}
