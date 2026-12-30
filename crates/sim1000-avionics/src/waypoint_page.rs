// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The pages with a waypoint of the database: an airport, an intersection, a beacon, a VOR or a visual
//! reporting point. What the crew chooses there stays when the page is left, and is lost with the power.
//!
//! Not here yet: the second page of an airport with its services, the frequency of an ILS on the page of a VOR, and
//! that a frequency goes to a radio.

use avionics_base::navdata::{NavPoint, PointKind, WrittenOffset};

use crate::dead_reckoning::Placed;
use crate::flight_plan::FlightPlan;
use crate::navigation_status::Ahead;
use crate::waypoint::{Duplicates, Field, Search, Waypoint};

mod facts;
mod work;

pub use facts::{AirportFacts, Beside, Facts, Kind, LINES, Service, ShownFrequency, ShownRunway};
pub(crate) use facts::{
    Part, airport_facts, as_much_of, facts, nearest_airport, reference, service_name,
    shown_frequency,
};
pub(crate) use work::Work;

/// The option of the menu that shows the end of the flight plan.
pub(crate) const VIEW_DESTINATION: &str = "View Destination Airport";

/// Which of the pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    /// That of an airport.
    Airport,
    /// That of an intersection.
    Intersection,
    /// That of a beacon.
    Ndb,
    /// That of a VOR.
    Vor,
    /// That of a visual reporting point.
    VisualPoint,
}

impl Sort {
    /// All of them, in the order of the knob.
    const ALL: [Self; 5] = [
        Self::Airport,
        Self::Intersection,
        Self::Ndb,
        Self::Vor,
        Self::VisualPoint,
    ];

    /// The one with this title. Those with the procedures of an airport have the airport of the first.
    pub(crate) fn of(title: &str) -> Option<Self> {
        Some(match title {
            "Airport Information"
            | "Departure Information"
            | "Arrival Information"
            | "Approach Information" => Self::Airport,
            "Intersection Information" => Self::Intersection,
            "NDB Information" => Self::Ndb,
            "VOR Information" => Self::Vor,
            "VRP Information" => Self::VisualPoint,
            _ => return None,
        })
    }

    /// What its waypoints are.
    const fn kind(self) -> PointKind {
        match self {
            Self::Airport => PointKind::Airport,
            Self::Intersection => PointKind::Fix,
            Self::Ndb => PointKind::Ndb,
            Self::Vor => PointKind::Vor,
            Self::VisualPoint => PointKind::VisualPoint,
        }
    }

    /// The last field of its first box, as 02177-03b#fig-5-30 and #fig-5-31 have them.
    const fn last(self) -> Field {
        match self {
            Self::Airport | Self::Ndb | Self::Vor => Field::City,
            Self::Intersection => Field::Ident,
            Self::VisualPoint => Field::Facility,
        }
    }
}

/// Where the cursor of the page stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Cursor {
    /// In a field of the waypoint, which its search tells.
    #[default]
    Waypoint,
    /// On the designation of the runway.
    Runway,
    /// On the frequency for the lights of the runway.
    Lights,
    /// On a frequency, counted from the first of all.
    Frequency(usize),
}

/// What the page shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaypointPage {
    /// Which page it is.
    pub sort: Sort,
    /// The waypoint, or the one that is found for what is being entered.
    pub waypoint: Option<Waypoint>,
    /// The letters of the waypoint.
    pub search: Search,
    /// What there is on it.
    pub facts: Option<Facts>,
    /// How far the clocks at an airport are from coordinated universal time today, where that is known.
    pub offset: Option<WrittenOffset>,
    /// The way to it from the aircraft, or to the one that is highlighted among several.
    pub way: Placed<Ahead>,
    /// The cursor, while it is on.
    pub cursor: Option<Cursor>,
    /// It is in the dark half of its flashing.
    pub is_dark: bool,
    /// Those of which the crew has to choose one.
    pub duplicates: Option<Duplicates>,
    /// The crew is told that what it has confirmed was not found because the database cannot be read. Basis:
    /// assumed, as with the flight plan.
    pub is_unreadable: bool,
}

/// The airport of the plan with which this page begins: the one that is flown to, or else the one at its end.
fn planned(sort: Sort, plan: &FlightPlan) -> Option<&NavPoint> {
    if sort != Sort::Airport {
        return None;
    }
    let active = plan.navigation().active();
    let active = active.and_then(|active| active.leg().ends_at());
    active
        .filter(|point| point.is_airport())
        .or_else(|| plan.destination())
}
