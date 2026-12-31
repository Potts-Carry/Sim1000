// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the hands of the crew work with where it chooses a waypoint: in the flight plan and in the window of the
//! direct course, on both displays.

use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_base::navdata::{AirportCriteria, NavDb};
use avionics_base::time::Time;
use avionics_plan::Here;

use crate::deck::Given;
use crate::engine_strip::{Counted, is_dark};
use crate::flight_plan::{FlightPlan, Variation};
use crate::minimum_altitude::{Minimum, MinimumOf};
use crate::navigation_source::Source;
use crate::procedure_loading::{Loading, LoadingPage};
use crate::setup::{North, Storage};
use crate::submenu::Recent;
use crate::user_points::{MakeError, Reference, UserPoint, UserPoints, nearest};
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
    /// How long the waypoints are kept that the crew makes.
    pub(crate) storage: &'a mut Storage,
    /// The airports that the crew wants among the nearest.
    pub(crate) airports: AirportCriteria,
    /// Whether satellites (GPS) are the active navigation source.
    pub(crate) by_satellites: bool,
}

impl Counted {
    /// The page on which the crew chooses a procedure. It has a minimum altitude only for the plan
    /// that is flown.
    pub(crate) fn loading_page(&self, loading: &Loading, now: Time) -> LoadingPage {
        let zero_ft = self.setup.qfe.zero_ft(self.instruments.altimeter.setting());
        let its = &self.instruments;
        let in_force = loading
            .is_flown()
            .then_some((&its.minimum, &its.minimum_of));
        loading.page((&self.plan, in_force), zero_ft, is_dark(now))
    }
}

impl<'a> Around<'a> {
    pub(crate) fn of(given: Given<'a>, counted: &'a mut Counted) -> Self {
        let ground = counted.plan.whereabouts(given.now, given.readings);
        let ground = ground.either();
        let by_satellites = counted.instruments.source() == Source::Satellites;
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
            storage: &mut counted.setup.storage,
            airports: counted.setup.near_airports.criteria(),
            by_satellites,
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

    /// Where magnetic north lies, for the radials of a reference.
    pub(crate) fn variation(&self) -> Variation {
        self.active().variation
    }

    /// The first name for a waypoint made on a map that no other one has: `MAP001` and so on. None: all are taken. Basis:
    /// assumed, requirement WPT-139.
    pub(crate) fn name_on_map(&self) -> Option<Ident> {
        let mut names =
            (1..=999_u16).filter_map(|count| Ident::written(format_args!("MAP{count:03}")).ok());
        let is_free =
            |name: &Ident| self.points.get(*name).is_none() && !self.active().has_own(*name);
        names.find(is_free)
    }

    /// Makes one that goes with the power, in the place of another such one with its name. One of that name which the crew
    /// keeps stays as it is, and where there is no room there is none.
    pub(crate) fn put_temporary(&mut self, ident: Ident, at: LatLon) {
        let kept = self.points.get(ident);
        if kept.is_some_and(|point| !point.is_temporary) {
            return;
        }
        let reference = Reference::Distance(nearest(at, self.database, self.variation()));
        let point = UserPoint {
            ident,
            at,
            reference,
            comment: reference.comment(),
            is_temporary: true,
        };
        if !self.points.replace(point) {
            self.points.try_add(point).ok();
        }
    }

    /// Makes a waypoint of the crew there, with the nearest VOR as its reference if one is known. A name in the active
    /// flight plan is not given again: that has it from a waypoint which the crew has deleted, at another place. Basis
    /// of both: assumed.
    pub(crate) fn make(&mut self, ident: Ident, at: LatLon) -> Result<(), MakeError> {
        if self.active().has_own(ident) && self.points.get(ident).is_none() {
            return Err(MakeError::Flown);
        }
        let from = nearest(at, self.database, self.variation());
        let reference = Reference::Distance(from);
        self.points.try_add(UserPoint {
            ident,
            at,
            reference,
            comment: reference.comment(),
            is_temporary: *self.storage == Storage::Temporary,
        })
    }
}
