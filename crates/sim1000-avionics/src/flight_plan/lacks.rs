// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew still has to do for the approach in the plan: requirement ANN-357.

use avionics_base::navdata::{FixRole, ProcedureKind};
use avionics_base::readings::Readings;
use avionics_base::time::Time;
use avionics_plan::Part;

use super::FlightPlan;
use super::localizer::{Handover, NEAR_NM, comes_nearer};
use crate::navigation_source::Source;
use crate::system_messages::Lacks;

impl FlightPlan {
    /// What the approach lacks for an aircraft in the air near its final fix, where this `is` the source of the course.
    /// `is_told`: that it is not activated has been told, and stays so while the aircraft flies about there.
    pub(crate) fn lacks(
        &self,
        now: Time,
        readings: &Readings<'_>,
        (is, is_told): (Source, bool),
    ) -> Option<Lacks> {
        let plan = self.navigation.plan();
        plan.procedure(ProcedureKind::Approach)?;
        let ground = self.whereabouts(now, readings).measured()?;
        let at = ground.at?;
        let find = |role| plan.legs().iter().position(|leg| leg.role() == role);
        let last = find(FixRole::Final).or_else(|| find(FixRole::MissedApproachPoint))?;
        let fix = plan.legs().get(last)?.known_end()?;
        if at.distance_nm(fix) >= NEAR_NM || is_on_ground(now, readings) {
            return None;
        }
        let place = self.navigation.active_place();
        let flown = place.and_then(|place| Some((place, plan.legs().get(place)?)));
        let Some((place, leg)) = flown.filter(|(_, leg)| leg.part() == Part::Approach) else {
            let track = ground.track.valid();
            let comes = track.is_some_and(|track| comes_nearer(at, track.0, fix));
            return (is_told || comes).then_some(Lacks::Activation);
        };
        if leg.role().is_missed() {
            return None;
        }
        self.localizer_khz()?;
        if self.tuned_to_it(now, readings).is_none() {
            return Some(Lacks::Frequency);
        }
        // Before the fix it becomes the source by itself, and only then the crew can have left it.
        let is_it = matches!(is, Source::Radio(which) if self.hears_it(which, now, readings));
        let has_come = place > last || self.approach.handover == Handover::Over(leg.id());
        (has_come && !is_it).then_some(Lacks::Source)
    }
}

/// Before the takeoff and after the landing nobody flies an approach.
fn is_on_ground(now: Time, readings: &Readings<'_>) -> bool {
    let airframe = readings.airframe.map(|told| told.read_at(now));
    airframe.unwrap_or_default().on_ground.known() == Some(true)
}
