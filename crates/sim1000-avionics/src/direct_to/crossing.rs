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
            Origin::Entered | Origin::Chosen => None,
        };
        its.or_else(|| {
            let waypoint = self.found?.waypoint;
            plan.leg_to(waypoint.ident, waypoint.at)
        })
    }

    /// The leg that is flown now, in the plan or outside of it, if it ends at the waypoint of the window.
    fn leg_flown<'a>(&self, plan: &'a FlightPlan) -> Option<&'a PlanLeg> {
        let flown = plan.navigation().active()?.leg();
        let is_it = match self.leg(plan) {
            Some(leg) => leg == flown.id(),
            None => {
                let there = self.found.map(|found| found.waypoint.at);
                flown.ends_at().map(|point| point.at) == there
            }
        };
        is_it.then_some(flown)
    }

    /// The altitude that the plan has at the waypoint.
    fn altitude_of_the_plan(&self, plan: &FlightPlan) -> Option<CrossingAltitude> {
        plan.altitude_direct(self.leg(plan)?)
    }

    /// What the direct course has that is flown already, if the window opens with its waypoint.
    pub(super) fn crossing_flown(&self, plan: &FlightPlan) -> Crossing {
        let direct = plan
            .navigation()
            .active()
            .and_then(|active| active.direct());
        let Some((leg, direct)) = self.leg_flown(plan).zip(direct) else {
            return Crossing::default();
        };
        Crossing {
            // What the plan has is looked up there, as it can change while the window is open.
            altitude: CrossingAltitude::of(leg.crew_altitude(), None)
                .filter(|_| self.altitude_of_the_plan(plan).is_none()),
            before_nm: libm::round(direct.before_nm) as u16,
            entry: None,
        }
    }

    /// The same with the altitude that the plan has at the waypoint, while the crew has given no other one.
    pub(super) fn crossing(&self, plan: &FlightPlan) -> Crossing {
        let own = self.crossing.altitude;
        Crossing {
            altitude: own.or_else(|| self.altitude_of_the_plan(plan)),
            ..self.crossing
        }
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
                self.crossing.before_nm = u16::try_from(nm).unwrap_or_default();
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

    /// Takes the altitude at the waypoint away, in the window and where the plan or the flight has it.
    pub(super) fn clear_crossing(&mut self, around: &mut Around<'_>) {
        // Another waypoint may be flown to by now, whose altitude is not that of the window.
        let flown = self.leg_flown(around.plan).map(PlanLeg::id);
        if let Some(leg) = self.leg(around.plan).or(flown) {
            around.plan.clear_altitude(leg, around.here);
        }
        self.crossing = Crossing::default();
    }

    /// How high the field lies, if the waypoint is an airport of which that is known.
    fn field_ft(&self) -> Option<i16> {
        let waypoint = self.found?.waypoint;
        let field = Some(waypoint).filter(|waypoint| waypoint.kind == PointKind::Airport);
        field?.point().elevation_ft.and_then(elevation)
    }
}
