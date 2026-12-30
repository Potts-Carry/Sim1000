// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the navigation says in the box at the top of the flight display.
//!
//! Not here yet: the kinds of legs that have a symbol of their own, and the messages of the flight plan.

use avionics_base::earth::{LatLon, wrap_360};
use avionics_base::legs::Path;
use avionics_base::memory::Ident;
use avionics_base::readings::{Bearing, Degrees};
use avionics_plan::Here;

use crate::arrival::Arrival;
use crate::dead_reckoning::Placed;
use crate::flight_plan::reckoned::Whereabouts;
use crate::flight_plan::{FlightPlan, Glidepath, Navigation};
use crate::integrity::Integrity;
use crate::setup::North;
use crate::turn_ahead::Announced;
use crate::vertical_navigation::VerticalPath;

/// What is flown now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Leg {
    /// Straight to a waypoint.
    Direct(Ident),
    /// From one waypoint to the next.
    Between(Ident, Ident),
    /// Along this course to or from a waypoint, which the crew has selected, from 1 to 360 degrees from the
    /// north of the display.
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

impl Ahead {
    /// Straight to a `place` with the aircraft `here`, where the north of the display lies `east` of true north.
    pub(crate) fn straight(place: LatLon, here: Here, east: Option<Degrees>) -> Self {
        let bearing = here.at.map(|at| at.course_deg(place)).zip(east);
        Self {
            distance_nm: here.at.map(|at| at.distance_nm(place)),
            bearing: bearing.map(|(deg, east)| from_north(deg, east)),
        }
    }
}

/// A bearing from true north as one from the north that lies `east` of it.
fn from_north(deg: f64, east: Degrees) -> Bearing {
    Bearing(wrap_360(deg - east.0))
}

/// What the box shows. The default is a flight without a plan.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct NavigationStatus {
    /// The active leg.
    pub leg: Option<Leg>,
    /// What stands in the place of the leg while the flight comes to its end.
    pub arrival: Option<Arrival>,
    /// What stands in the place of both while the next leg is seconds ahead.
    pub announced: Option<Announced>,
    /// The way down to the altitudes of the plan, from a minute before it begins.
    pub way_down: Option<VerticalPath>,
    /// The path down of an approach by satellite, where there is a scale for it.
    pub glidepath: Option<Glidepath>,
    /// It begins within a minute. That stands in the place of the way to the end of the leg.
    pub begins_descent: bool,
    /// The way to its end.
    pub ahead: Placed<Ahead>,
    /// What there is to say of the position from the satellites, beside the compass.
    pub integrity: Integrity,
    /// The sign that the aircraft is too low for the final fix ahead is there.
    pub is_low: bool,
}

impl NavigationStatus {
    /// What there is to say with the aircraft where `ground` has it, by this `north`. Of the satellites, of the
    /// descent and of the end of the flight it says nothing: that takes a memory, which others have.
    pub(crate) fn of(plan: &FlightPlan, ground: &Placed<Whereabouts>, north: North) -> Self {
        let navigation = plan.navigation();
        let ground = ground.map(|ground| ground.seen_from(north));
        let ahead = |ground: &Whereabouts| {
            let figures = navigation.to_active(ground.here()).unwrap_or_default();
            let bearing = figures.course_deg.zip(ground.east.valid());
            Ahead {
                distance_nm: figures.nm,
                bearing: bearing.map(|(deg, east)| from_north(deg, east)),
            }
        };
        Self {
            leg: selected(plan, north).or_else(|| leg(navigation)),
            ahead: ground.as_ref().map(ahead),
            ..Self::default()
        }
    }
}

/// The waypoint while the crew selects the course.
fn selected(plan: &FlightPlan, north: North) -> Option<Leg> {
    let to = plan.navigation().active()?.leg().ends_at()?.ident;
    Some(Leg::Selected(plan.selected_from(north)?, to))
}

/// The active leg. There is none for a kind that is not here yet, and for one that ends at no waypoint.
fn leg(navigation: &Navigation) -> Option<Leg> {
    let active = navigation.active()?;
    let to = active.leg().ends_at()?.ident;
    let path = active.leg().leg().path();
    if active.direct().is_some() || matches!(path, Path::Direct) {
        return Some(Leg::Direct(to));
    }
    let from = active.from_ident();
    match (path, from) {
        (Path::Track | Path::Course { .. }, Some(from)) => Some(Leg::Between(from, to)),
        // The first of a plan is flown straight from where the aircraft was when it became active.
        (Path::Start | Path::Track, None) => Some(Leg::Direct(to)),
        _ => None,
    }
}
