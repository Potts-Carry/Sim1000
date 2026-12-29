// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the hands of the crew work with where it chooses a waypoint: in the flight plan and in the window of the
//! direct course, on both displays.

use avionics_base::navdata::{AirportCriteria, NavDb};
use avionics_base::time::Time;
use avionics_plan::Here;

use crate::deck::Given;
use crate::engine_strip::{Counted, is_dark};
use crate::flight_plan::FlightPlan;
use crate::minimum_altitude::{Minimum, MinimumOf};
use crate::procedure_loading::{Loading, LoadingPage};
use crate::setup::North;
use crate::submenu::Recent;
use crate::user_points::UserPoints;
use crate::waypoint::Index;

/// What a deck has for the hands of a step.
pub(crate) struct Around<'a> {
    pub(crate) points: &'a mut UserPoints,
    /// The one that is worked on.
    pub(crate) plan: &'a mut FlightPlan,
    /// The active one, where that is another.
    pub(crate) active: Option<&'a FlightPlan>,
    /// The waypoints that the crew has taken last.
    pub(crate) recent: &'a mut Recent,
    pub(crate) database: &'a dyn NavDb,
    /// Where the aircraft is, measured or reckoned.
    pub(crate) here: Here,
    /// From which the display counts its courses, and the crew those that are entered.
    pub(crate) north: North,
    /// The minimum altitude, and for which approach it is.
    pub(crate) minimum: &'a mut Minimum,
    pub(crate) minimum_of: &'a mut MinimumOf,
    /// The airports that the crew wants among the nearest.
    pub(crate) airports: AirportCriteria,
}

impl Counted {
    /// The page on which the crew chooses a procedure. Without a minimum altitude it is for a stored plan.
    pub(crate) fn loading_page(&self, loading: &Loading, now: Time) -> LoadingPage {
        let zero_ft = self.setup.qfe.zero_ft(self.instruments.altimeter.setting());
        let its = &self.instruments;
        let in_force = loading
            .stored()
            .is_none()
            .then_some((&its.minimum, &its.minimum_of));
        loading.page((&self.plan, in_force), zero_ft, is_dark(now))
    }
}

impl<'a> Around<'a> {
    pub(crate) fn of(given: Given<'a>, counted: &'a mut Counted) -> Self {
        let ground = counted.plan.whereabouts(given.now, given.readings);
        let ground = ground.either();
        Self {
            points: &mut counted.points,
            plan: &mut counted.plan,
            active: None,
            recent: &mut counted.recent,
            database: given.database,
            here: ground.here(),
            north: counted.setup.units.north,
            minimum: &mut counted.instruments.minimum,
            minimum_of: &mut counted.instruments.minimum_of,
            airports: counted.setup.near_airports.criteria(),
        }
    }

    /// Whether the plan that is worked on is the active one, and not a stored one.
    pub(crate) const fn is_flown(&self) -> bool {
        self.active.is_none()
    }

    /// The active plan, whichever one is worked on.
    pub(crate) fn active(&self) -> &FlightPlan {
        self.active.unwrap_or(self.plan)
    }

    /// Where the crew finds a waypoint by its name.
    pub(crate) fn index(&self) -> Index<'_> {
        Index::new(self.points, self.database, self.here.at)
    }
}
