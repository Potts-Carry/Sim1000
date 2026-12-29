// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! When the localizer of an approach takes the place of the satellites as the source of the course.

use avionics_base::earth::wrap_180;
use avionics_base::navdata::{ApproachGuidance, ProcedureKind};
use avionics_base::readings::{Kilohertz, Readings};
use avionics_base::time::Time;

use avionics_plan::LegId;

use super::FlightPlan;
use crate::navigation_source::{Deviation, Source, is_localizer, radio};
use crate::radios::Which;
use crate::setup::North;

/// The final fix is nearer than this, nautical miles.
const NEAR_NM: f64 = 15.0;
/// The bar of the plan is nearer to the middle than this. One is the second dot.
const BESIDE: f64 = 1.2;

/// How far the source has come on the leg to the final fix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Handover {
    /// The localizer becomes the source where the aircraft comes near its course.
    Ahead,
    /// It does as soon as a radio is tuned to it, wherever the aircraft is on this leg: after vectors.
    AtOnce(LegId),
    /// It has been the source on this leg. What the crew chooses then stays.
    Over(LegId),
}

impl FlightPlan {
    /// The radio whose localizer becomes the source in this step, where that `is` the source until now.
    pub(crate) fn hand_over(
        &mut self,
        now: Time,
        readings: &Readings<'_>,
        is: Source,
    ) -> Option<Which> {
        let leg = self.leg_to_final_fix()?;
        let is_its_own = |which: &Which| {
            let radio = radio(readings, *which, now);
            self.is_its_localizer(radio.active.valid())
        };
        let ready = match is {
            Source::Satellites => [Which::First, Which::Second].into_iter().find(is_its_own),
            Source::Radio(which) => Some(which).filter(is_its_own),
        };
        let ready = ready?;
        let is_due = match self.approach.handover {
            Handover::Over(its) if its == leg => false,
            Handover::AtOnce(its) if its == leg => true,
            _ => self.meets_the_final_course(now, readings),
        };
        if !is_due {
            return None;
        }
        // Where the crew was first it has come too.
        self.approach.handover = Handover::Over(leg);
        (is == Source::Satellites).then_some(ready)
    }

    /// Whether this is the frequency of the localizer by which its approach is flown, or any localizer's where the
    /// database does not tell which that is.
    fn is_its_localizer(&self, active: Option<Kilohertz>) -> bool {
        let plan = self.navigation.plan();
        let approach = plan.procedure(ProcedureKind::Approach).filter(|approach| {
            matches!(
                approach.guidance,
                ApproachGuidance::Ils | ApproachGuidance::Localizer
            )
        });
        // Of one that has just been loaded the database is asked in the next step.
        let Some(station_khz) = approach.and_then(|approach| self.approach.station_khz(approach))
        else {
            return false;
        };
        let is_it = |Kilohertz(khz): Kilohertz| {
            station_khz.is_none_or(|station| (khz - f64::from(station)).abs() < 1.0)
        };
        is_localizer(active) && active.is_some_and(is_it)
    }

    /// Whether the aircraft is near the final fix and the line to it, and comes nearer to the fix.
    fn meets_the_final_course(&self, now: Time, readings: &Readings<'_>) -> bool {
        let Some(ground) = self.whereabouts(now, readings).measured() else {
            return false;
        };
        let fix = self
            .navigation
            .active()
            .and_then(|active| active.leg().known_end());
        let (Some(at), Some(track), Some(fix)) = (ground.at, ground.track.valid(), fix) else {
            return false;
        };
        let course = self.course(Some(at), None, North::True);
        let is_beside = matches!(
            course.and_then(|course| course.deviation),
            Some(Deviation::Right(by)) if by.abs() < BESIDE
        );
        let comes_nearer = wrap_180(track.0 - at.course_deg(fix)).abs() < 90.0;
        is_beside && comes_nearer && at.distance_nm(fix) < NEAR_NM
    }
}
