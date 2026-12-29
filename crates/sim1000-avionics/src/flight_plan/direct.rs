// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A waypoint is flown to direct, whether it is in the plan or not.

use avionics_base::earth::{LatLon, wrap_360};
use avionics_base::memory::Ident;
use avionics_base::navdata::{NavPoint, PointKind};
use avionics_base::readings::Bearing;
use avionics_plan::{ActiveLeg, Direct, Here, LegId, PlanCommand};
use avionics_systems::selected::SelectedHeading;

use super::FlightPlan;
use crate::setup::North;

/// To what the crew flies direct.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Destination {
    /// The leg of the plan that ends there, if it is meant.
    pub(crate) leg: Option<LegId>,
    pub(crate) point: NavPoint,
}

impl FlightPlan {
    /// The end of this leg of the plan. None where that ends at no point, or is not there any more.
    pub(crate) fn end_of(&self, id: LegId) -> Option<Destination> {
        let leg = self
            .navigation
            .plan()
            .legs()
            .iter()
            .find(|leg| leg.id() == id)?;
        Some(Destination {
            leg: Some(id),
            point: leg.ends_at()?.clone(),
        })
    }

    /// The waypoint that is flown to now, in the plan or outside of it.
    pub(crate) fn flown_to(&self) -> Option<Destination> {
        let leg = self.navigation.active()?.leg();
        Some(Destination {
            leg: self.navigation.active_place().map(|_| leg.id()),
            point: leg.ends_at()?.clone(),
        })
    }

    /// Whether a waypoint of the crew with this name is in the plan, or is flown to outside of it.
    pub(crate) fn has_own(&self, ident: Ident) -> bool {
        let flown = self.navigation.active().map(ActiveLeg::leg);
        let mut legs = self.navigation.plan().legs().iter().chain(flown);
        legs.any(|leg| {
            let end = leg.ends_at();
            end.is_some_and(|point| point.kind == PointKind::User && point.ident == ident)
        })
    }

    /// Whether a direct course is flown that can be cancelled. While the crew selects the course with the
    /// softkey it cannot, which is assumed: that has its own way back.
    pub(crate) fn is_direct(&self) -> bool {
        let active = self.navigation.active();
        active.is_some_and(|active| active.direct().is_some()) && self.selected().is_none()
    }

    /// The course with which the great circle from the place `from` arrives at a waypoint, in whole degrees from
    /// this `north` there, as a course of the crew counts. From far away it is another figure than the bearing:
    /// 02177-03b#fig-5-38.
    pub(crate) fn course_into(&self, waypoint: LatLon, from: LatLon, north: North) -> Option<u16> {
        let back = waypoint.course_deg(from);
        let east = (north.everywhere(self.variation).0)(waypoint)?;
        let into = Bearing(wrap_360(back + 180.0 - east));
        SelectedHeading::next_to(into).map(SelectedHeading::degrees)
    }

    /// Flies there from where the aircraft is `here`, on the great circle or on the `course` that the crew has
    /// entered, in whole degrees from this north at the waypoint. False: the plan does not allow it, or nobody
    /// knows where north is there, and nothing has changed.
    pub(crate) fn fly_direct(
        &mut self,
        to: Destination,
        (course, north): (Option<u16>, North),
        here: Here,
    ) -> bool {
        let east = (north.everywhere(self.variation).0)(to.point.at);
        let course_deg = course
            .zip(east)
            .map(|(degrees, east)| wrap_360(f64::from(degrees) + east));
        if course.is_some() && course_deg.is_none() {
            return false;
        }
        let direct = Direct {
            course_deg,
            ..Direct::STRAIGHT
        };
        // The other display may have taken the leg out.
        let leg = to.leg.filter(|leg| self.end_of(*leg).is_some());
        let command = match leg {
            Some(leg) => PlanCommand::DirectTo { leg, direct },
            None => PlanCommand::DirectToPoint {
                point: to.point,
                direct,
            },
        };
        self.carry_out(&command, here).is_ok()
    }

    /// Leaves the direct course for the closest leg of the plan. False: there is none.
    pub(crate) fn cancel_direct(&mut self, here: Here) -> bool {
        self.is_direct() && self.carry_out(&PlanCommand::CancelDirect, here).is_ok()
    }
}
