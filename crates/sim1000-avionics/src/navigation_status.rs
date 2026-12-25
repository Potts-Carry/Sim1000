// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the navigation says in the box at the top of the flight display.

use avionics_base::memory::Ident;
use avionics_base::readings::Bearing;

/// What is flown now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Leg {
    /// Straight to a waypoint.
    Direct(Ident),
    /// From one waypoint to the next.
    Between(Ident, Ident),
}

/// The way to the next waypoint.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ahead {
    /// Its distance in nautical miles.
    pub distance_nm: f64,
    /// Its bearing, from the same north as the heading.
    pub bearing: Bearing,
}

/// What the box shows. The default is a flight without a plan.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct NavigationStatus {
    /// The active leg.
    pub leg: Option<Leg>,
    /// The way to its end, as far as it is known.
    pub ahead: Option<Ahead>,
    /// Whether the position is only reckoned.
    pub dead_reckoning: bool,
}
