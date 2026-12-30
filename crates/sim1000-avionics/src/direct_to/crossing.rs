// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The altitude at the waypoint of the window, and how far before the waypoint it is to be reached.
//!
//! Requirement FPL-133. The first click of the small ring opens an entry with what is there, as in the list of the plan,
//! and only the key that confirms or the one that takes back closes it: requirement VNV-107.
//!
//! Not here yet: a distance behind the waypoint.

use avionics_base::earth::LatLon;
use avionics_base::navdata::PointKind;
use avionics_plan::{LegId, PlanLeg};

use super::{Cursor, DirectTo, Origin};
use crate::altitude_entry::{AltitudeEntry, CrossingAltitude};
use crate::around::Around;
use crate::flight_plan::FlightPlan;
use crate::setup::elevation;
use crate::setup_page::{NumberEntry, Shape};
use crate::vertical_navigation::designated;

/// Three figures for so many nautical miles.
const MILES: Shape = Shape {
    has_sign: false,
    largest: &[9, 9, 9],
};

/// The altitude at which the waypoint is crossed.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Crossing {
    /// The altitude. None: nothing leads there.
    pub altitude: Option<CrossingAltitude>,
    /// So many nautical miles before the waypoint it is to be reached.
    pub before_nm: u16,
    /// What is being entered in one of the two fields.
    pub entry: Option<CrossingEntry>,
}

/// What is being entered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrossingEntry {
    /// The altitude.
    Altitude(AltitudeEntry),
    /// The distance before the waypoint.
    Before(NumberEntry),
}

/// What the crew has given in the window. The rest is what counts at the waypoint.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Own {
    altitude: Option<CrossingAltitude>,
    before_nm: Option<u16>,
    pub(super) entry: Option<CrossingEntry>,
}

impl CrossingEntry {
    /// So many nautical miles before the waypoint.
    #[must_use]
    pub fn before(nm: u16) -> Self {
        Self::Before(NumberEntry::of(Some(nm.into()), MILES))
    }

    /// Goes so many places on, and not beyond the first and the last.
    pub(super) fn go(&mut self, clicks: i8) {
        match self {
            Self::Altitude(entry) => entry.go(clicks),
            Self::Before(figures) => figures.go(clicks),
        }
    }

    fn turn(&mut self, clicks: i8) {
        match self {
            Self::Altitude(entry) => entry.turn(clicks),
            Self::Before(figures) => figures.turn(clicks),
        }
    }
}

impl DirectTo {
    /// The leg of the plan that ends at the waypoint of the window, whichever way that has come there.
    pub(super) fn leg(&self, plan: &FlightPlan) -> Option<LegId> {
        let its = match self.origin {
            Origin::Plan(leg) => leg.filter(|leg| plan.end_of(*leg).is_some()),
            Origin::Entered | Origin::Chosen | Origin::Pointed => None,
        };
        its.or_else(|| {
            let waypoint = self.found?.waypoint;
            plan.leg_to(waypoint.ident, waypoint.at)
        })
    }

    /// The leg that is flown now, in the plan or outside of it, if it ends at the waypoint of the window.
    fn leg_flown<'a>(&self, plan: &'a FlightPlan) -> Option<&'a PlanLeg> {
        let navigation = plan.navigation();
        let flown = navigation.active()?.leg();
        let is_it = if navigation.active_place().is_some() {
            self.leg(plan) == Some(flown.id())
        } else {
            let its = self.found.map(|found| found.waypoint);
            let ends = flown.ends_at().map(|point| (point.ident, point.at));
            ends == its.map(|waypoint| (waypoint.ident, waypoint.at))
        };
        is_it.then_some(flown)
    }

    /// The altitude that the plan has at the waypoint.
    fn altitude_of_the_plan(&self, plan: &FlightPlan) -> Option<CrossingAltitude> {
        plan.altitude_direct(self.leg(plan)?)
    }

    /// The altitude of the direct course that is flown to the waypoint, where the plan does not have it: outside of the
    /// plan, also when a waypoint in it has the same name and place, and at the airport from which the flight began.
    fn altitude_of_the_course(&self, plan: &FlightPlan) -> Option<CrossingAltitude> {
        let flown = self.leg_flown(plan)?;
        plan.navigation().active()?.direct()?;
        let is_in_plan = self.leg(plan) == Some(flown.id());
        // One that the arrival has published counts too, also once the arrival is out of the plan.
        designated(plan.navigation().plan(), flown)
            .filter(|_| !is_in_plan || self.altitude_of_the_plan(plan).is_none())
    }

    /// How far before the waypoint the direct course has its altitude that is flown there.
    fn before_of_the_course(&self, plan: &FlightPlan) -> u16 {
        let direct = self
            .leg_flown(plan)
            .and_then(|_| plan.navigation().active()?.direct());
        direct.map_or(0, |direct| libm::round(direct.before_nm) as u16)
    }

    /// What the window shows: what the crew has given there, and otherwise what counts at the waypoint now. That can
    /// change while the window is open.
    pub(super) fn crossing(&self, plan: &FlightPlan) -> Crossing {
        Crossing {
            altitude: self
                .altitude_to_fly(plan)
                .or_else(|| self.altitude_of_the_plan(plan)),
            before_nm: self.before_to_fly(plan),
            entry: self.crossing.entry,
        }
    }

    /// The altitude that a direct course from here on needs to be told. None: that of the plan counts, if it has one.
    pub(super) fn altitude_to_fly(&self, plan: &FlightPlan) -> Option<CrossingAltitude> {
        let own = self.crossing.altitude;
        own.or_else(|| self.altitude_of_the_course(plan))
    }

    /// The distance before the waypoint that goes with it.
    pub(super) fn before_to_fly(&self, plan: &FlightPlan) -> u16 {
        let own = self.crossing.before_nm;
        own.unwrap_or_else(|| self.before_of_the_course(plan))
    }

    /// Turns the small ring in one of the two fields. The distance belongs to an altitude, and no way down leads to
    /// some of the points of an approach: there nothing can be entered.
    pub(super) fn turn_crossing(&mut self, clicks: i8, plan: &FlightPlan) {
        if let Some(entry) = &mut self.crossing.entry {
            entry.turn(clicks);
            return;
        }
        let now = self.crossing(plan);
        let can_be = self.leg(plan).is_none_or(|leg| plan.leads_down_to(leg));
        let mut entry = match self.cursor {
            Cursor::Altitude if can_be => CrossingEntry::Altitude(AltitudeEntry::of(now.altitude)),
            Cursor::Before if now.altitude.is_some() => CrossingEntry::before(now.before_nm),
            _ => return,
        };
        entry.turn(clicks.saturating_sub(clicks.signum()));
        self.crossing.entry = Some(entry);
    }

    /// Confirms what stands in one of the two fields, and goes on to the next one. A distance that is not less than
    /// that to the waypoint is not accepted.
    pub(super) fn enter_crossing(&mut self, around: &Around<'_>) {
        match self.crossing.entry {
            Some(CrossingEntry::Altitude(entry)) => match entry.enter(self.field_ft()) {
                Ok(altitude) => self.crossing.altitude = Some(altitude),
                Err(asks) => {
                    self.crossing.entry = Some(CrossingEntry::Altitude(asks));
                    return;
                }
            },
            Some(CrossingEntry::Before(figures)) => {
                let nm = figures.number();
                let there = self.found.map(|found| found.waypoint.at);
                let to_go = |from: LatLon| there.map(|there| from.distance_nm(there));
                let to_go_nm = around.here.at.and_then(to_go);
                if to_go_nm.is_some_and(|to_go_nm| f64::from(nm) >= to_go_nm) {
                    return;
                }
                self.crossing.before_nm = u16::try_from(nm).ok();
            }
            None => {}
        }
        self.crossing.entry = None;
        self.cursor = if self.cursor == Cursor::Altitude {
            Cursor::Before
        } else {
            Cursor::Activate
        };
    }

    /// The leg that has the altitude which counts at the waypoint, if that can be taken from it.
    fn leg_to_clear(&self, plan: &FlightPlan) -> Option<LegId> {
        let of_the_course = self.altitude_of_the_course(plan);
        let flown = self.leg_flown(plan).map(PlanLeg::id);
        let of_the_plan = self.altitude_of_the_plan(plan);
        let leg = of_the_course
            .and(flown)
            .or_else(|| of_the_plan.and(self.leg(plan)));
        leg.filter(|leg| plan.can_clear_altitude(*leg))
    }

    /// Whether there is an altitude that can be taken away.
    pub(super) fn can_clear(&self, plan: &FlightPlan) -> bool {
        self.crossing.altitude.is_some() || self.leg_to_clear(plan).is_some()
    }

    /// Takes the altitude at the waypoint away, in the window and where the plan or the flight has it.
    pub(super) fn clear_crossing(&mut self, around: &mut Around<'_>) {
        if let Some(leg) = self.leg_to_clear(around.plan) {
            around.plan.clear_altitude(leg, around.here);
        }
        self.crossing = Own::default();
    }

    /// How high the field lies, if the waypoint is an airport of which that is known.
    fn field_ft(&self) -> Option<i16> {
        let waypoint = self.found?.waypoint;
        let field = Some(waypoint).filter(|waypoint| waypoint.kind == PointKind::Airport);
        field?.point().elevation_ft.and_then(elevation)
    }
}
