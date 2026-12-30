// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A waypoint is flown to direct, whether it is in the plan or not.

use avionics_base::command::can;
use avionics_base::earth::{LatLon, wrap_360};
use avionics_base::memory::{Ident, List};
use avionics_base::navdata::{NavPoint, PointKind};
use avionics_base::readings::Bearing;
use avionics_plan::{ActiveLeg, CrewAltitude, Direct, Here, LegId, PlanCommand, PlanLeg};
use avionics_systems::selected::SelectedHeading;

use super::{FlightPlan, LEGS};
use crate::altitude_entry::CrossingAltitude;
use crate::setup::North;
use crate::vertical_navigation::{designated, leads_down};

/// To what the crew flies direct.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Destination {
    /// The leg of the plan that ends there, if it is meant.
    pub(crate) leg: Option<LegId>,
    pub(crate) point: NavPoint,
}

/// How the crew wants to come there.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct How {
    /// The course in whole degrees from this north at the waypoint. None: the great circle from where the aircraft is.
    pub(crate) course: Option<u16>,
    pub(crate) north: North,
    /// The altitude at the waypoint. None: that of the plan, if it has one.
    pub(crate) altitude: Option<CrossingAltitude>,
    /// So many nautical miles before the waypoint it is to be reached.
    pub(crate) before_nm: u16,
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

    /// The leg of the plan that ends at this point: the one that is flown or the first ahead, or else the first of all.
    /// None too while the plan cannot be flown.
    pub(crate) fn leg_to(&self, ident: Ident, at: LatLon) -> Option<LegId> {
        let plan = self.navigation.plan();
        let legs = plan.legs();
        let now = self.navigation.active_place().unwrap_or_default();
        let ends_there = |leg: &&PlanLeg| {
            let end = leg.ends_at();
            end.is_some_and(|end| end.ident == ident && end.at == at)
        };
        let ahead = legs.iter().skip(now).find(ends_there);
        let leg = ahead.or_else(|| legs.iter().find(ends_there));
        leg.filter(|_| !plan.is_locked()).map(PlanLeg::id)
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

    /// The altitude to which a way down leads at the end of this leg when that is flown direct to.
    pub(crate) fn altitude_direct(&self, leg: LegId) -> Option<CrossingAltitude> {
        let plan = self.navigation.plan();
        designated(plan, &plan.flown_direct(leg, Direct::STRAIGHT)?)
    }

    /// Whether the crew can give the end of this leg an altitude to fly down to.
    pub(crate) fn leads_down_to(&self, leg: LegId) -> bool {
        let plan = self.navigation.plan();
        let mut legs = plan.legs().iter();
        legs.any(|one| one.id() == leg && leads_down(plan, one))
    }

    /// Flies there from where the aircraft is `here`. False: the plan does not allow it, or nobody knows where north
    /// is there, and nothing has changed.
    pub(crate) fn fly_direct(&mut self, to: Destination, how: How, here: Here) -> bool {
        let east = (how.north.everywhere(self.variation).0)(to.point.at);
        let course_deg = how
            .course
            .zip(east)
            .map(|(degrees, east)| wrap_360(f64::from(degrees) + east));
        if how.course.is_some() && course_deg.is_none() {
            return false;
        }
        let direct = Direct {
            course_deg,
            altitude: how
                .altitude
                .map_or(CrewAltitude::Published, CrewAltitude::from),
            before_nm: how.before_nm.into(),
        };
        let leg = to.leg;
        let command = match leg {
            Some(leg) => PlanCommand::DirectTo { leg, direct },
            None => PlanCommand::DirectToPoint {
                point: to.point,
                direct,
            },
        };
        if can(&self.navigation, &command, &here).is_err() {
            return false;
        }
        if let Some(leg) = leg {
            self.designate(leg, how.altitude, here);
        }
        self.carry_out(&command, here).is_ok()
    }

    /// Keeps an altitude of the crew in the plan, so that it counts for the next leg too once this one is behind, and
    /// takes away those before it: requirement VNV-091. One at the same point stays, as a hold there is flown at that.
    fn designate(&mut self, leg: LegId, altitude: Option<CrossingAltitude>, here: Here) {
        if let Some(altitude) = altitude {
            let altitude = altitude.into();
            // The airport from which the flight begins has none in the plan, and that of the direct course counts.
            self.carry_out(&PlanCommand::SetAltitude { leg, altitude }, here)
                .ok();
        }
        let plan = self.navigation.plan();
        let place = plan.place_of(leg).unwrap_or_default();
        let ends = |leg: &PlanLeg| leg.ends_at().map(|point| (point.ident, point.at));
        let there = plan.legs().get(place).and_then(ends);
        let mut before = List::<LegId, LEGS>::new();
        for one in plan.legs().iter().take(place) {
            if ends(one) != there && designated(plan, one).is_some() {
                // There is room for as many as the plan has.
                before.push(one.id()).ok();
            }
        }
        for leg in before.items() {
            let altitude = CrewAltitude::Off;
            let command = PlanCommand::SetAltitude {
                leg: *leg,
                altitude,
            };
            self.carry_out(&command, here).ok();
        }
    }

    /// Whether the altitude at the end of this leg can be taken away. The plan keeps that of a direct course to the
    /// airport from which the flight began.
    pub(crate) fn can_clear_altitude(&self, leg: LegId) -> bool {
        let altitude = CrewAltitude::Off;
        let command = PlanCommand::SetAltitude { leg, altitude };
        can(&self.navigation, &command, &Here { at: None }).is_ok()
    }

    /// Takes the altitude away at the end of this leg.
    pub(crate) fn clear_altitude(&mut self, leg: LegId, here: Here) {
        let altitude = CrewAltitude::Off;
        self.carry_out(&PlanCommand::SetAltitude { leg, altitude }, here)
            .ok();
    }

    /// Leaves the direct course for the closest leg of the plan. False: there is none.
    pub(crate) fn cancel_direct(&mut self, here: Here) -> bool {
        self.is_direct() && self.carry_out(&PlanCommand::CancelDirect, here).is_ok()
    }
}
