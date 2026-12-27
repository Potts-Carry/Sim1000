// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The phase of a flight along the plan, and the scale of the deviation that belongs to it.
//!
//! Not here yet: the phases on a departure, an approach and a missed approach, the oceanic one, a scale that
//! the crew chooses, and that the phase is amber under cautionary conditions.

use avionics_base::earth::LatLon;
use avionics_plan::{FlightPhase, PhaseReach, TerminalAirports};

/// The phase of the flight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Phase {
    /// Near the airport of departure or the destination.
    Terminal,
    /// Between the two.
    Enroute,
}

impl Phase {
    /// The one for that of the core. None for one that is not here yet.
    pub(super) const fn of(phase: FlightPhase) -> Option<Self> {
        match phase {
            FlightPhase::Terminal => Some(Self::Terminal),
            FlightPhase::Enroute => Some(Self::Enroute),
            FlightPhase::Approach | FlightPhase::MissedApproach => None,
        }
    }

    /// The deviation at the second dot, nautical miles: 02177-03b#tab-2-3.
    const fn full_nm(self) -> f64 {
        match self {
            Self::Terminal => 1.0,
            Self::Enroute => 2.0,
        }
    }
}

/// Where the phases begin and end: 02177-03b#s2-1-changing-the-selected-gps-cdi-setting. That an approach is
/// not terminal before the airport is near, and that one begins also behind its final fix, is assumed.
pub(super) const REACH: PhaseReach = PhaseReach {
    departure_nm: 30.0,
    destination_nm: 31.0,
    approach_nm: 2.0,
    airports: TerminalAirports::BothEnds,
    with_procedures: true,
    with_approach: false,
    inside_final_fix: true,
};

/// The scale, which goes over to that of another phase along the way: from two miles to one, or back, while
/// the aircraft flies one mile.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct CourseScale {
    at: LatLon,
    /// The deviation at the second dot, nautical miles.
    pub(super) full_nm: f64,
}

impl CourseScale {
    /// The scale with the aircraft `at` this place, where it was `before` until now. A first one is that of
    /// its phase.
    pub(super) fn next(before: Option<Self>, at: LatLon, phase: Phase) -> Self {
        let to = phase.full_nm();
        let full_nm = before.map_or(to, |before| {
            let flown_nm = before.at.distance_nm(at);
            before.full_nm + (to - before.full_nm).min(flown_nm).max(-flown_nm)
        });
        Self { at, full_nm }
    }
}

#[cfg(test)]
mod tests;
