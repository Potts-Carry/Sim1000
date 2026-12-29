// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The phase of a flight along the plan, and the scale of the deviation that belongs to it.
//!
//! Not here yet: the cautionary conditions besides a reckoned place under which the phase is amber.

use avionics_base::earth::{LatLon, wrap_180};
use avionics_base::legs::{Code, Flown, Path, Segment};
use avionics_base::navdata::FixRole;
use avionics_plan::{FlightPhase, Part, PhaseReach, PlanLeg, TerminalAirports};

use super::{Approach, Navigation};

/// The phase of the flight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Phase {
    /// Straight out along a departure procedure.
    Departure,
    /// Near the airport of departure or the destination.
    Terminal,
    /// Between the two.
    Enroute,
    /// Between them where the nearest airport is far away.
    Oceanic,
    /// On the final course of an approach, or near it.
    Approach(Approach),
    /// Straight on along a missed approach.
    MissedApproach,
}

impl Phase {
    /// The one of a flight along the plan with the aircraft `at` this place, on the `approach` that there is
    /// for it there, which begins so many miles before its fix. None without a leg that is flown.
    pub(super) fn of(
        navigation: &Navigation,
        at: LatLon,
        approach_nm: f64,
        approach: impl FnOnce() -> Option<Approach>,
    ) -> Option<Self> {
        let reach = PhaseReach {
            approach_nm,
            ..REACH
        };
        Some(match navigation.phase(at, &reach)? {
            FlightPhase::Terminal if departs_straight(navigation) => Self::Departure,
            FlightPhase::MissedApproach if misses_straight(navigation) => Self::MissedApproach,
            FlightPhase::Terminal | FlightPhase::MissedApproach => Self::Terminal,
            FlightPhase::Enroute => Self::Enroute,
            FlightPhase::Approach => approach().map_or(Self::Terminal, Self::Approach),
        })
    }

    /// The deviation at the second dot, nautical miles: 02177-03b#tab-2-3. That of an approach is this one where
    /// it begins, and its final course says how it goes on.
    pub(super) const fn full_nm(self) -> f64 {
        match self {
            Self::Departure | Self::MissedApproach => 0.3,
            Self::Terminal | Self::Approach(_) => WIDE_NM,
            Self::Enroute => 2.0,
            Self::Oceanic => 4.0,
        }
    }
}

/// The scale is narrower than this only on an approach and at the beginning of a procedure.
pub(super) const WIDE_NM: f64 = 1.0;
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

/// Whether the flight goes on straight along the final course, and has not begun to turn away from it.
fn misses_straight(navigation: &Navigation) -> bool {
    let plan = navigation.plan();
    let mut legs = plan.legs().iter().zip(plan.figures());
    let to_the_point = legs.find(|(leg, _)| leg.role() == FixRole::MissedApproachPoint);
    let course = to_the_point.and_then(|(_, figures)| figures.course_deg);
    let first = plan.legs().iter().position(|leg| leg.role().is_missed());
    let is_aligned = first
        .zip(course)
        .is_some_and(|(first, course)| is_straight(navigation, first, course));
    is_aligned && !is_turning_away(navigation)
}

/// Whether the aircraft is in a turn along the active leg that leads away from its course.
fn is_turning_away(navigation: &Navigation) -> bool {
    let piece = navigation.flown().and_then(Flown::piece);
    piece.is_some_and(|piece| match piece {
        Segment::Arc { sweep_deg, .. } => sweep_deg.abs() > ALIGNED_DEG,
        Segment::Line { .. } => false,
    })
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

/// The scale. From two miles to one, or back, it goes over along the way, while the aircraft flies one mile. As
/// fast it narrows on an approach that is joined late, so that the bar does not jump: PFD-290. To that of
/// another procedure, and to a wider one from there, it goes at once.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct CourseScale {
    at: LatLon,
    /// The deviation at the second dot, nautical miles.
    pub(super) full_nm: f64,
}

impl CourseScale {
    /// The scale with the aircraft `at` this place in this phase, where it was `before` until now and has to
    /// come `to` so many nautical miles.
    pub(super) fn next(before: Option<Self>, at: LatLon, phase: Phase, to: f64) -> Self {
        let is_approach = matches!(phase, Phase::Approach(_));
        let goes_over = |before: &Self| {
            let is_wide = before.full_nm >= WIDE_NM && to >= WIDE_NM;
            is_wide || (is_approach && to < before.full_nm)
        };
        let full_nm = before.filter(goes_over).map_or(to, |before| {
            let flown_nm = before.at.distance_nm(at);
            before.full_nm + (to - before.full_nm).min(flown_nm).max(-flown_nm)
        });
        Self { at, full_nm }
    }
}

#[cfg(test)]
mod tests;
