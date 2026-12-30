// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The flight plan, as the autopilot reads it.

use avionics_afcs::autopilot::BANKED_IN_S;
use avionics_afcs::inputs::{Glidepath, Plan, Steering};
use avionics_base::earth::{FEET_PER_NM, LatLon};
use avionics_base::legs::Steer;

use super::Flying;
use crate::deck::Given;
use crate::flight_plan::{self, Held, Navigation};
use crate::navigation_source::Source;

/// Where the plan leads an aircraft `at` this place that is so fast over the ground.
///
/// It is the way on which it brings the aircraft to its line, and not that line alone: from the course that the crew
/// has selected through a waypoint the two differ.
fn steering(navigation: &Navigation, at: LatLon, ground_kt: f64) -> Option<Steering> {
    let active = navigation.active()?;
    let flown = navigation.flown();
    let steer = flown.and_then(|flown| Some((flown, flown.steer(active.leg().leg(), at)?)));
    let Some((flown, steer)) = steer else {
        // The leg has no line of its own.
        let line = navigation.guidance(at)?;
        return Some(Steering::Line {
            course_deg: line.course_deg,
            beside_nm: line.across_nm?,
            bend_nm: None,
        });
    };
    Some(match steer {
        Steer::Along(line) => Steering::Line {
            course_deg: line.course_deg,
            beside_nm: line.across_nm,
            bend_nm: flown.radius_ahead_nm(at, ground_kt / 3_600.0 * BANKED_IN_S),
        },
        Steer::Heading { deg, turn } => Steering::Heading {
            heading_deg: deg,
            side: turn,
        },
    })
}

impl Flying<'_> {
    pub(super) fn plan(&self) -> Option<Plan> {
        let Given { now, readings, .. } = self.given;
        let plan = &self.counted.plan;
        let navigation = plan.navigation();
        navigation.active()?;
        let ground = plan.whereabouts(now, readings).either();
        let ground_kt = ground.ground_speed.valid().map(|speed| speed.0);
        // A place that was reckoned for too long leads nowhere any more, and its bar is gone.
        let shown = self.of_the_plan();
        let leads = shown.is_some_and(|shown| shown.deviation.is_some() || shown.is_heading);
        let at = ground.at.filter(|_| leads);
        let is_source = self.counted.instruments.source() == Source::Satellites;
        let altitude = self.counted.altitude_above_sea(now, readings);
        let path = || plan.glidepath(now, readings, altitude, &self.counted.augmentation);
        let path = is_source.then(path).flatten();
        let held = plan.held();
        Some(Plan {
            steering: at.and_then(|at| steering(navigation, at, ground_kt.unwrap_or_default())),
            // This aircraft has no bank of its own for a plan that does: AFC-395.
            steers_by_bank: false,
            arc: self.kept.arc,
            approach: plan.guidance_ahead(),
            glidepath: path
                .zip(ground_kt)
                .and_then(|(path, kt)| glidepath(path, kt)),
            is_glidepath_lost: plan.has_lost_glidepath(),
            is_localizer_ahead: is_source && plan.is_localizer_ahead(now, readings),
            has_changed_to_localizer: !is_source && self.kept.has_gone_over,
            is_past_final_fix: plan.is_past_final_fix(),
            is_suspended: held == Some(Held::ByPlan),
            is_course_held: held == Some(Held::ByCrew),
        })
    }
}

/// The path of the approach, once it guides: AFC-319. One that is only shown on the leg before the final fix is not to
/// be captured.
fn glidepath(path: flight_plan::Glidepath, ground_kt: f64) -> Option<Glidepath> {
    let flight_plan::Glidepath::Guides(lies) = path else {
        return None;
    };
    Some(Glidepath {
        up: lies.above,
        up_ft: lies.above_ft,
        path_fpm: -lies.slope * ground_kt * FEET_PER_NM / 60.0,
    })
}
