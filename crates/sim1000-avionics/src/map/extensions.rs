// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The lines that prolong the runways of the airports in the flight plan: 02177-03b#tab-5-3, requirement MAP-188.
//!
//! They follow from the plan and the database, and are the same on every map. An airport is asked for once, and in one
//! step no more than one is.

use avionics_base::memory::Ident;
use avionics_base::navdata::{Airport, NavDb, PointKind};
use avionics_base::time::Time;
use avionics_plan::PlanLeg;

use super::marks::{AGAIN, is_fault};
use super::{Few, Spot};
use crate::flight_plan::FlightPlan;

/// How far each reaches from the end of its runway. Basis: assumed, requirement MAP-299.
const LONG_NM: f64 = 10.0;
/// So many airports of a plan have them, and so many lines there are together. Basis: assumed, requirement MAP-299.
const AIRPORTS: usize = 16;
const LINES: usize = 160;

/// The lines, and how far the database has been asked for them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Extensions {
    /// Each from the end of its runway outwards.
    pub lines: Few<[Spot; 2], LINES>,
    /// The airports of the plan, of which so many have been asked for.
    airports: Few<Ident, AIRPORTS>,
    asked: usize,
    /// The database failed at the next one then.
    failed: Option<Time>,
}

impl Extensions {
    /// None of them.
    pub(super) const NONE: Self = Self {
        lines: Few::NONE,
        airports: Few::NONE,
        asked: 0,
        failed: None,
    };

    /// These, as far as there is room for them.
    pub fn of(lines: impl IntoIterator<Item = [Spot; 2]>) -> Self {
        Self {
            lines: Few::of(lines),
            ..Self::NONE
        }
    }

    /// There are more than have room.
    #[must_use]
    pub const fn is_cut(&self) -> bool {
        self.lines.is_cut || self.airports.is_cut
    }

    /// The database could not be read.
    #[must_use]
    pub const fn has_failed(&self) -> bool {
        self.failed.is_some()
    }

    pub(super) fn clear(&mut self) {
        self.lines.clear();
        self.airports.clear();
        self.asked = 0;
        self.failed = None;
    }

    /// Goes on with those of this `plan`, if the crew has switched them on. True: the database was asked.
    pub(super) fn follow(
        &mut self,
        (now, is_on): (Time, bool),
        plan: &FlightPlan,
        database: &dyn NavDb,
    ) -> bool {
        if !is_on {
            self.clear();
            return false;
        }
        let airports = plan_airports(plan);
        if airports != self.airports {
            self.clear();
            self.airports = airports;
        }
        let waits = self
            .failed
            .and_then(|then| now.since(then))
            .is_some_and(|passed| passed < AGAIN);
        let next = self.airports.iter().nth(self.asked).filter(|_| !waits);
        let Some(ident) = next.copied() else {
            return false;
        };
        let answer = database.airport(&ident, &mut |airport| self.prolong(airport));
        self.failed = answer.is_err_and(is_fault).then_some(now);
        if self.failed.is_none() {
            self.asked = self.asked.saturating_add(1);
        }
        true
    }

    fn prolong(&mut self, airport: &Airport<'_>) {
        for end in airport.runways.iter().flat_map(|runway| &runway.ends) {
            let is_known = end.threshold.is_on_earth() && end.course_deg.is_finite();
            if is_known {
                let far = end.threshold.moved(end.course_deg + 180.0, LONG_NM);
                self.lines.push([end.threshold, far].map(Spot::of));
            }
        }
    }
}

/// Each airport of the plan once: where it begins and ends, since its legs can name a runway there, and those between.
fn plan_airports(plan: &FlightPlan) -> Few<Ident, AIRPORTS> {
    let mut airports: Few<Ident, AIRPORTS> = Few::NONE;
    let plan = plan.navigation().plan();
    let ends = [plan.origin(), plan.destination()].into_iter().flatten();
    let between = plan.legs().iter().filter_map(PlanLeg::point);
    let points = ends.map(|end| &end.airport).chain(between);
    for point in points.filter(|point| point.kind == PointKind::Airport) {
        if !airports.iter().any(|other| *other == point.ident) {
            airports.push(point.ident);
        }
    }
    airports
}
