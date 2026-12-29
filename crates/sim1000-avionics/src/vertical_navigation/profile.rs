// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The way down in figures, as the page with the active flight plan has it below the list.

use core::time::Duration;

use avionics_plan::PlanLeg;

use super::VerticalNavigation;
use crate::flight_plan::Navigation;
use crate::leg_name::LegName;

/// What the time in the box is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Until {
    /// Until the descent begins.
    Top(Option<Duration>),
    /// Until it ends.
    Bottom(Option<Duration>),
}

impl Default for Until {
    fn default() -> Self {
        Self::Top(None)
    }
}

/// What stands in the box. What nobody knows is not there. By default that is everything, as while the crew does not
/// want to be led down.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct VerticalProfile {
    /// The point to which the way leads, and the altitude there in feet above the sea.
    pub target: Option<(LegName, f64)>,
    /// The time to where the aircraft begins or ends to descend.
    pub until: Until,
    /// The rate of climb that keeps to the path at the present speed over the ground, feet per minute: below nothing.
    pub path_fpm: Option<f64>,
    /// The angle of the path in degrees, below nothing too.
    pub angle_deg: Option<f64>,
    /// The rate of climb that leads to the target from here, feet per minute.
    pub required_fpm: Option<f64>,
    /// How far the aircraft is above the path, feet.
    pub above_ft: Option<f64>,
}

impl VerticalNavigation {
    /// What stands in the box while this plan is flown. The time, the rate that is required and the distance to the
    /// path are only there while the path can be followed, and the last two only while the flight display has them
    /// too: requirement VNV-100.
    pub(crate) fn figures(&self, navigation: &Navigation) -> VerticalProfile {
        let Some(way) = self.way else {
            return VerticalProfile::default();
        };
        let plan = navigation.plan();
        // One outside the plan is flown direct to.
        let direct = navigation.active().map(|active| active.leg());
        let mut legs = plan.legs().iter().chain(direct);
        let leg = legs.find(|leg: &&PlanLeg| leg.id() == way.leg);
        let is_followed = self.found.is_ok();
        let time = |seconds: Option<f64>| {
            let seconds = seconds.filter(|_| is_followed)?;
            Duration::try_from_secs_f64(seconds.max(0.0)).ok()
        };
        let until = way
            .descent
            .map_or_else(Until::default, |descent| match descent.has_begun {
                true => Until::Bottom(time(descent.to_go_s)),
                false => Until::Top(time(descent.top_s)),
            });
        let line = self.shown().and(way.descent);
        VerticalProfile {
            target: leg.map(|leg| (LegName::of(leg), way.target_ft)),
            until,
            path_fpm: way
                .descent
                .and_then(|descent| descent.path_fpm)
                .map(|fpm| -fpm),
            angle_deg: way.descent.map(|descent| -descent.crossing.angle_deg),
            required_fpm: line.and_then(|descent| descent.needed_fpm).map(|fpm| -fpm),
            above_ft: line.map(|descent| descent.above_path_ft),
        }
    }
}
