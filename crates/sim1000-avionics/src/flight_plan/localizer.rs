// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! When the localizer of an approach takes the place of the satellites as the source of the course.

use avionics_base::earth::{LatLon, wrap_180};
use avionics_base::navdata::{ApproachGuidance, ProcedureKind};
use avionics_base::readings::{Kilohertz, Readings};
use avionics_base::time::Time;

use avionics_plan::LegId;

use super::FlightPlan;
use crate::navigation_source::{Deviation, Source, is_localizer, radio};
use crate::radios::Which;
use crate::setup::North;

/// The final fix is nearer than this, nautical miles.
pub(super) const NEAR_NM: f64 = 15.0;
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

/// Whether an aircraft `at` this place comes nearer to the `fix` on this track.
pub(super) fn comes_nearer(at: LatLon, track_deg: f64, fix: LatLon) -> bool {
    wrap_180(track_deg - at.course_deg(fix)).abs() < 90.0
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
        let ready = match is {
            Source::Satellites => self.tuned_to_it(now, readings),
            Source::Radio(which) => {
                Some(which).filter(|which| self.hears_it(*which, now, readings))
            }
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

    /// The first radio that is tuned to the localizer of the approach.
    pub(super) fn tuned_to_it(&self, now: Time, readings: &Readings<'_>) -> Option<Which> {
        let mut radios = [Which::First, Which::Second].into_iter();
        radios.find(|which| self.hears_it(*which, now, readings))
    }

    /// Whether this radio is.
    pub(super) fn hears_it(&self, which: Which, now: Time, readings: &Readings<'_>) -> bool {
        self.is_its_localizer(radio(readings, which, now).active.valid())
    }

    /// The frequency of the localizer by which the approach in the plan is flown, in kilohertz, or that the database
    /// does not tell which that is. None for an approach by something else, and until the database was asked.
    pub(super) fn localizer_khz(&self) -> Option<Option<u32>> {
        let plan = self.navigation.plan();
        let approach = plan.procedure(ProcedureKind::Approach).filter(|approach| {
            matches!(
                approach.guidance,
                ApproachGuidance::Ils | ApproachGuidance::Localizer
            )
        });
        self.approach.station_khz(approach?)
    }

    /// Whether this is that frequency, or any localizer's where the database does not tell it.
    fn is_its_localizer(&self, active: Option<Kilohertz>) -> bool {
        let Some(station_khz) = self.localizer_khz() else {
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
        is_beside && comes_nearer(at, track.0, fix) && at.distance_nm(fix) < NEAR_NM
    }
}
