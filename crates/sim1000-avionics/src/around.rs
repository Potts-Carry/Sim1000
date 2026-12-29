// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the hands of the crew work with where it chooses a waypoint: in the flight plan and in the window of the
//! direct course, on both displays.

use avionics_base::navdata::{AirportCriteria, NavDb};
use avionics_plan::Here;

use crate::deck::Given;
use crate::engine_strip::Counted;
use crate::flight_plan::FlightPlan;
use crate::setup::North;
use crate::submenu::Recent;
use crate::user_points::UserPoints;
use crate::waypoint::Index;

/// What a deck has for the hands of a step.
pub(crate) struct Around<'a> {
    pub(crate) points: &'a mut UserPoints,
    pub(crate) plan: &'a mut FlightPlan,
    /// Whether it is the one that is flown, and not a stored one.
    pub(crate) is_flown: bool,
    /// The waypoints that the crew has taken last.
    pub(crate) recent: &'a mut Recent,
    pub(crate) database: &'a dyn NavDb,
    /// Where the aircraft is, measured or reckoned.
    pub(crate) here: Here,
    /// From which the display counts its courses, and the crew those that are entered.
    pub(crate) north: North,
    /// The airports that the crew wants among the nearest.
    pub(crate) airports: AirportCriteria,
}

impl<'a> Around<'a> {
    pub(crate) fn of(given: Given<'a>, counted: &'a mut Counted) -> Self {
        let ground = counted.plan.whereabouts(given.now, given.readings);
        let ground = ground.either();
        Self {
            points: &mut counted.points,
            plan: &mut counted.plan,
            is_flown: true,
            recent: &mut counted.recent,
            database: given.database,
            here: ground.here(),
            north: counted.setup.units.north,
            airports: counted.setup.near_airports.criteria(),
        }
    }

    /// Where the crew finds a waypoint by its name.
    pub(crate) fn index(&self) -> Index<'_> {
        Index::new(self.points, self.database, self.here.at)
    }
}
