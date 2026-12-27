// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The phase of a flight along the plan, and the scale of the deviation that belongs to it.
//!
//! Not here yet: the phases on an approach, the oceanic one, a scale that the crew chooses, and that the
//! phase is amber under cautionary conditions.

use avionics_base::earth::{LatLon, wrap_180};
use avionics_base::legs::{Code, Path};
use avionics_base::navdata::FixRole;
use avionics_plan::{FlightPhase, Part, PhaseReach, PlanLeg, TerminalAirports};

use super::Navigation;

/// The phase of the flight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Phase {
    /// Straight out along a departure procedure.
    Departure,
    /// Near the airport of departure or the destination.
    Terminal,
    /// Between the two.
    Enroute,
    /// Straight on along a missed approach.
    MissedApproach,
}

impl Phase {
    /// The one of a flight along the plan with the aircraft `at` this place. None for one that is not here
    /// yet, and without a leg that is flown.
    pub(super) fn of(navigation: &Navigation, at: LatLon) -> Option<Self> {
        match navigation.phase(at, &REACH)? {
            FlightPhase::Terminal if departs_straight(navigation) => Some(Self::Departure),
            FlightPhase::MissedApproach if misses_straight(navigation) => {
                Some(Self::MissedApproach)
            }
            FlightPhase::Terminal | FlightPhase::MissedApproach => Some(Self::Terminal),
            FlightPhase::Enroute => Some(Self::Enroute),
            FlightPhase::Approach => None,
        }
    }

    /// The deviation at the second dot, nautical miles: 02177-03b#tab-2-3.
    const fn full_nm(self) -> f64 {
        match self {
            Self::Departure | Self::MissedApproach => 0.3,
            Self::Terminal => WIDE_NM,
            Self::Enroute => 2.0,
        }
    }
}

/// The scale is narrower than this only at the beginning of a procedure, where it changes at once.
const WIDE_NM: f64 = 1.0;
/// A leg is aligned with a course up to so many degrees. Basis: assumed.
const ALIGNED_DEG: f64 = 3.0;
/// The kinds of leg that belong to the narrow scale at the beginning of a procedure:
/// 02177-03b#s2-1-changing-the-selected-gps-cdi-setting.
const NARROW: [Code; 12] = [
    Code::Ca,
    Code::Cd,
    Code::Cf,
    Code::Ci,
    Code::Cr,
    Code::Df,
    Code::Fa,
    Code::Fc,
    Code::Fd,
    Code::Fm,
    Code::If,
    Code::Tf,
];

/// Whether the flight goes on straight out from the runway. Without a known runway the first leg says where
/// that is, which is assumed.
fn departs_straight(navigation: &Navigation) -> bool {
    let plan = navigation.plan();
    let origin = plan.origin().and_then(|origin| origin.runway.as_ref());
    let runway = origin.map(|runway| runway.course_deg);
    let places = plan.places(Part::Departure);
    let first = || {
        let mut legs = plan.legs().iter().zip(plan.figures()).skip(places.start);
        legs.find_map(|(leg, figures)| figures.course_deg.filter(|_| is_flown(leg)))
    };
    let course = runway.or_else(first);
    places.contains(&navigation.active_place().unwrap_or(usize::MAX))
        && course.is_some_and(|course| is_straight(navigation, places.start, course))
}

/// Whether the flight goes on straight along the final course.
fn misses_straight(navigation: &Navigation) -> bool {
    let plan = navigation.plan();
    let mut legs = plan.legs().iter().zip(plan.figures());
    let to_the_point = legs.find(|(leg, _)| leg.role() == FixRole::MissedApproachPoint);
    let course = to_the_point.and_then(|(_, figures)| figures.course_deg);
    let first = plan.legs().iter().position(|leg| leg.role().is_missed());
    first
        .zip(course)
        .is_some_and(|(first, course)| is_straight(navigation, first, course))
}

/// Whether all legs from the `first` to the active one keep to this course, those before the active one end
/// at an altitude, and the active one is of a kind that belongs to it.
fn is_straight(navigation: &Navigation, first: usize, course: f64) -> bool {
    let (Some(active), Some(place)) = (navigation.active(), navigation.active_place()) else {
        return false;
    };
    let keeps =
        |deg: Option<f64>| deg.is_some_and(|deg| wrap_180(deg - course).abs() <= ALIGNED_DEG);
    let plan = navigation.plan();
    let legs = plan.legs().iter().zip(plan.figures());
    let mut before = legs
        .take(place)
        .skip(first)
        .filter(|(leg, _)| is_flown(leg));
    active.direct().is_none()
        && NARROW.contains(&active.leg().leg().code())
        && keeps(active.figures().course_deg)
        && before.all(|(leg, figures)| {
            matches!(leg.leg().code(), Code::Ca | Code::Fa) && keeps(figures.course_deg)
        })
}

/// Not the point with which a procedure begins.
const fn is_flown(leg: &PlanLeg) -> bool {
    !matches!(leg.leg().path(), Path::Start)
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

/// The scale. From two miles to one, or back, it goes over along the way, while the aircraft flies one mile.
/// To the narrow one of a procedure, and from there, it goes at once.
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
        let goes_over = |before: &Self| before.full_nm >= WIDE_NM && to >= WIDE_NM;
        let full_nm = before.filter(goes_over).map_or(to, |before| {
            let flown_nm = before.at.distance_nm(at);
            before.full_nm + (to - before.full_nm).min(flown_nm).max(-flown_nm)
        });
        Self { at, full_nm }
    }
}

#[cfg(test)]
mod tests;
