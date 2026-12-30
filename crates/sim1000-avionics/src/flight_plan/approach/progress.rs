// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! How far the flight has come on the plan and its approach, as the autopilot asks it.

use avionics_base::earth::{FEET_PER_NM, LatLon};
use avionics_base::legs::Path;
use avionics_base::navdata::{ApproachGuidance, FixRole, ProcedureKind};
use avionics_base::readings::{Kilohertz, Readings};
use avionics_base::time::Time;
use avionics_plan::{LegId, Part};

use crate::flight_plan::FlightPlan;
use crate::flight_plan::localizer::Handover;
use crate::navigation_source::radio;
use crate::radios::Which;

/// So high a glideslope leads over the threshold, feet. Basis: assumed, AFC-400.
const CROSSING_FT: f64 = 50.0;

impl FlightPlan {
    /// Since the crew has chosen to be led to the final course by the controller: which of the legs that a hand has
    /// activated that was. None once another one was, and once the localizer is the source.
    pub(crate) fn led_by_vectors(&self) -> Option<u32> {
        matches!(self.approach.handover, Handover::AtOnce(_)).then_some(self.begun)
    }

    /// The arc that is the active leg, and which of the legs that a hand has activated was the last before that.
    pub(crate) fn arc(&self) -> Option<(LegId, u32)> {
        let active = self.navigation.active()?;
        let is_arc = matches!(active.leg().leg().path(), Path::Arc { .. });
        (is_arc && active.direct().is_none()).then(|| (active.leg().id(), self.begun))
    }

    /// The places of the final fix, of the end of the approach and of the active leg.
    fn on_approach(&self) -> Option<[usize; 3]> {
        let legs = self.navigation.plan().legs();
        let find = |role| {
            let its = |leg: &avionics_plan::PlanLeg| leg.part() == Part::Approach;
            legs.iter().position(|leg| its(leg) && leg.role() == role)
        };
        let end = find(FixRole::MissedApproachPoint)?;
        let fix = find(FixRole::Final).unwrap_or(end);
        Some([fix, end, self.navigation.active_place()?])
    }

    /// The final fix is behind, and the end of the approach ahead.
    pub(crate) fn is_past_final_fix(&self) -> bool {
        self.on_approach()
            .is_some_and(|[fix, end, active]| fix < active && active <= end)
    }

    /// By what the approach in the plan guides, until its missed approach begins.
    pub(crate) fn guidance_ahead(&self) -> Option<ApproachGuidance> {
        let approach = self.navigation.plan().procedure(ProcedureKind::Approach)?;
        let active = self.navigation.active()?.leg();
        (!active.role().is_missed()).then_some(approach.guidance)
    }

    /// The approach has a localizer that becomes the source by itself on the way to the final fix, and a radio is
    /// tuned to it.
    pub(crate) fn is_localizer_ahead(&self, now: Time, readings: &Readings<'_>) -> bool {
        let is_before = self
            .on_approach()
            .is_some_and(|[fix, _, active]| active <= fix);
        let has_been = |leg| matches!(self.approach.handover, Handover::Over(its) if its == leg);
        let is_due = self.leg_to_final_fix().is_none_or(|leg| !has_been(leg));
        is_before && is_due && self.tuned_to_it(now, readings).is_some()
    }

    /// Where the station of the approach stands, while this radio is tuned to it.
    pub(crate) fn its_station(
        &self,
        which: Which,
        now: Time,
        readings: &Readings<'_>,
    ) -> Option<LatLon> {
        let approach = self.navigation.plan().procedure(ProcedureKind::Approach)?;
        let path = self.approach.path_of(approach)?;
        let Kilohertz(active) = radio(readings, which, now).active.valid()?;
        let is_it = |khz: u32| (active - f64::from(khz)).abs() < 1.0;
        path.station_at
            .filter(|_| path.station_khz.is_some_and(is_it))
    }

    /// The distance from here to where the glideslope of the approach meets the runway, nautical miles, and its angle
    /// below the horizon.
    pub(crate) fn slope_to_the_runway(&self, at: Option<LatLon>) -> [Option<f64>; 2] {
        let plan = self.navigation.plan();
        let mut legs = plan.legs().iter();
        let last = legs
            .find(|leg| leg.part() == Part::Approach && leg.role() == FixRole::MissedApproachPoint);
        let angle_deg = last.and_then(|leg| leg.leg().angle_deg).map(|deg| -deg);
        let angle_deg = angle_deg.filter(|deg| *deg > 0.0);
        let approach = plan.procedure(ProcedureKind::Approach);
        let kept = approach.and_then(|approach| self.approach.path_of(approach));
        let threshold = kept.and_then(|kept| kept.threshold);
        let beyond_nm = angle_deg.map_or(0.0, |deg| {
            CROSSING_FT / libm::tan(deg.to_radians()) / FEET_PER_NM
        });
        let runway_nm = at
            .zip(threshold)
            .map(|(at, there)| at.distance_nm(there) + beyond_nm);
        [runway_nm, angle_deg]
    }
}
