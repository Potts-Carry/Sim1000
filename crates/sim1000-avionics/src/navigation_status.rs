// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the navigation says in the box at the top of the flight display.
//!
//! Not here yet: the kinds of legs that have a symbol of their own, and the messages of the flight plan.

use avionics_base::earth::wrap_360;
use avionics_base::legs::Path;
use avionics_base::memory::Ident;
use avionics_base::readings::{Bearing, Degrees};
use avionics_base::time::Time;
use avionics_plan::{Here, PlanLeg};

use crate::engine_strip::is_dark;
use crate::flight_plan::{Cue, FlightPlan, Navigation};

/// What is flown now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Leg {
    /// Straight to a waypoint.
    Direct(Ident),
    /// From one waypoint to the next.
    Between(Ident, Ident),
    /// Along this course to or from a waypoint, which the crew has selected, from 1 to 360 degrees.
    Selected(u16, Ident),
}

/// The way to the next waypoint, as far as it is known.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Ahead {
    /// Its distance in nautical miles.
    pub distance_nm: Option<f64>,
    /// Its bearing, from the same north as the heading.
    pub bearing: Option<Bearing>,
}

/// What the box shows. The default is a flight without a plan.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct NavigationStatus {
    /// The active leg.
    pub leg: Option<Leg>,
    /// What is said of the next turn, in the place of the leg.
    pub cue: Option<Cue>,
    /// It flashes, and is dark now.
    pub is_dark: bool,
    /// The way to its end.
    pub ahead: Ahead,
    /// Whether the position is only reckoned.
    pub dead_reckoning: bool,
}

impl NavigationStatus {
    /// What there is to say with the aircraft `here`, where magnetic north lies `east` of true north.
    pub(crate) fn of(plan: &FlightPlan, here: Here, east: Option<Degrees>, now: Time) -> Self {
        let navigation = plan.navigation();
        let figures = navigation.to_active(here).unwrap_or_default();
        let bearing = figures.course_deg.zip(east);
        Self {
            leg: selected(plan).or_else(|| leg(navigation)),
            // Only while it is counted down; that the letters go out meanwhile is assumed.
            is_dark: plan.cue().is_some_and(|cue| cue.seconds.is_some()) && is_dark(now),
            cue: plan.cue(),
            ahead: Ahead {
                distance_nm: figures.nm,
                bearing: bearing.map(|(deg, east)| Bearing(wrap_360(deg - east.0))),
            },
            dead_reckoning: false,
        }
    }
}

/// The waypoint while the crew selects the course.
fn selected(plan: &FlightPlan) -> Option<Leg> {
    let to = plan.navigation().active()?.leg().ends_at()?.ident;
    Some(Leg::Selected(plan.selected()?, to))
}

/// The active leg. There is none for a kind that is not here yet, and for one that ends at no waypoint.
fn leg(navigation: &Navigation) -> Option<Leg> {
    let active = navigation.active()?;
    let to = active.leg().ends_at()?.ident;
    let path = active.leg().leg().path();
    if active.direct().is_some() || matches!(path, Path::Direct) {
        return Some(Leg::Direct(to));
    }
    let before = navigation.active_place()?.checked_sub(1);
    let before = before.and_then(|place| navigation.plan().legs().get(place));
    let from = before.and_then(PlanLeg::ends_at).map(|from| from.ident);
    match (path, from) {
        (Path::Track | Path::Course { .. }, Some(from)) => Some(Leg::Between(from, to)),
        // The first of a plan is flown straight from where the aircraft was when it became active.
        (Path::Start | Path::Track, None) => Some(Leg::Direct(to)),
        _ => None,
    }
}
