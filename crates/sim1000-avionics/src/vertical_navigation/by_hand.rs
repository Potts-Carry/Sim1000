// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew changes of the way down: its angle or the rate that goes with it, and that it begins at once.

use avionics_plan::{DescentPath, LegId, PlanLeg, Progress};
use libm::{atan, tan};

use super::{Begun, Numbers, VerticalNavigation, designated, designated_ft, leg_of};
use crate::altitude_entry::CrossingAltitude;
use crate::flight_plan::{FlightPlan, Navigation};

/// What the crew can change in the box with the way down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileField {
    /// The rate that keeps to the path.
    Rate,
    /// The angle of the path.
    Angle,
}

/// The value in whole steps after these clicks. Those to the right make it less steep, as its number grows then with
/// the sign that stands before it. One that lies between two steps goes to the next one with the first click.
fn turned(value: f64, step: f64, clicks: i8) -> f64 {
    let to_next = if clicks > 0 { 0.99 } else { 0.01 };
    let steps = (value / step + to_next) as i32;
    f64::from(steps.saturating_sub(i32::from(clicks))) * step
}

/// Whether this leg of the plan is not behind the aircraft yet.
fn is_ahead(navigation: &Navigation, leg: &PlanLeg) -> bool {
    let place = navigation.plan().place_of(leg.id());
    let progress = place.and_then(|place| navigation.progress(place));
    progress.is_some_and(|progress| progress != Progress::Behind)
}

impl VerticalNavigation {
    /// Whether there is an angle that the crew can change.
    pub(crate) fn has_angle(&self) -> bool {
        self.way.is_some_and(|way| way.descent.is_some())
    }

    /// Changes the angle, by itself or by the rate. It counts from this step on: requirement VNV-104. A click that
    /// leads beyond what a path may have does nothing.
    pub(crate) fn change(&mut self, field: ProfileField, clicks: i8) {
        let Some((numbers, path)) = &mut self.path else {
            return;
        };
        let Some(descent) = self.way.as_mut().and_then(|way| way.descent.as_mut()) else {
            return;
        };
        let leg = descent.crossing.leg;
        let ground_kt = self.aircraft.ground_kt.unwrap_or_default();
        let mut choose = |clicks| match (field, descent.path_fpm) {
            (ProfileField::Angle, _) => {
                let angle_deg = turned(descent.crossing.angle_deg, numbers.angle_step_deg, clicks);
                let is_one = path.choose_angle(leg, angle_deg).is_ok();
                if is_one {
                    // The next clicks of this step go on from there.
                    let more =
                        tan(angle_deg.to_radians()) / tan(descent.crossing.angle_deg.to_radians());
                    descent.crossing.angle_deg = angle_deg;
                    descent.path_fpm = descent.path_fpm.map(|fpm| fpm * more);
                }
                is_one
            }
            (ProfileField::Rate, Some(before)) => {
                let fpm = turned(before, numbers.rate_step_fpm, clicks);
                let is_one = path.choose_rate(leg, fpm, ground_kt).is_ok();
                if is_one {
                    let slope = tan(descent.crossing.angle_deg.to_radians()) * fpm / before;
                    descent.crossing.angle_deg = atan(slope).to_degrees();
                    descent.path_fpm = Some(fpm);
                }
                is_one
            }
            // Nobody knows which rate goes with an angle while it is not known how fast the aircraft is.
            (ProfileField::Rate, None) => true,
        };
        // As many of the clicks count as lead to a path that may be.
        let all = (1..=clicks.saturating_abs()).rev();
        let is_changed = all
            .map(|some| some.saturating_mul(clicks.signum()))
            .any(&mut choose);
        if is_changed {
            // It still goes down at once, past the altitudes that lie before.
            let angle_deg = Some(descent.crossing.angle_deg);
            let begun = self.begun.filter(|begun| begun.leg == leg);
            self.begun = begun.map(|begun| Begun { angle_deg, ..begun });
        }
    }

    /// Where a descent leads that begins at once: to the end of the leg `at` the cursor, or without an altitude there to
    /// the first one ahead that has one. None: there is none, or the aircraft cannot go down to it from here.
    pub(crate) fn below(
        &self,
        plan: &FlightPlan,
        at: Option<LegId>,
    ) -> Option<(LegId, CrossingAltitude)> {
        let navigation = plan.navigation();
        let its = navigation.plan();
        let mut can_be = its.legs().iter().filter(|leg| {
            let counts = designated(its, leg).is_some();
            counts && is_ahead(navigation, leg)
        });
        let first = can_be.clone().next();
        let chosen = can_be.find(|leg| Some(leg.id()) == at);
        let leg = chosen.or(first)?;
        self.begun_to(plan, leg.id())?;
        Some((leg.id(), designated(its, leg)?))
    }

    /// Goes down to the end of this leg from here, spread over the whole way there. Where that is not possible any more
    /// nothing changes.
    pub(crate) fn begin(&mut self, plan: &FlightPlan, leg: LegId) {
        if let Some(path) = self.begun_to(plan, leg) {
            self.path = Some(path);
            let navigation = plan.navigation();
            let altitude = leg_of(navigation, leg);
            let altitude = altitude.and_then(|leg| designated(navigation.plan(), leg));
            self.begun = altitude.map(|altitude| Begun {
                leg,
                altitude,
                angle_deg: None,
            });
            // It comes after every direct course so far, also after one of this step.
            self.directs = plan.directs();
        }
    }

    /// The path that begins here. None: there is none to it, or the crew does not want to be led.
    fn begun_to(&self, plan: &FlightPlan, leg: LegId) -> Option<(Numbers, DescentPath)> {
        let (numbers, mut path) = self.path.filter(|_| self.is_on() && !plan.is_reckoning())?;
        let navigation = plan.navigation();
        let its = navigation.plan();
        let wanted = |leg: &PlanLeg| designated_ft(its, leg, self.sea);
        path.fly_direct(leg, navigation, &self.aircraft, wanted)
            .ok()?;
        Some((numbers, path))
    }
}
