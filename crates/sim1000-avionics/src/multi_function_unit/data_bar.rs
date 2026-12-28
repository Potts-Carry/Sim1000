// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the data bar says of the active flight plan.
//!
//! While the crew selects the course that one is the desired track, as beside the compass, and the time is that to
//! the waypoint also with it behind. Basis of both: assumed.

use core::time::Duration;

use avionics_base::readings::{Knots, Readings};
use avionics_base::time::Time;
use avionics_plan::Here;

use crate::flight_plan::FlightPlan;
use crate::multi_function_display::Datum;
use crate::navigation_status::NavigationStatus;
use crate::unit::{track, variation};
use crate::user_page::here;

/// The field has two figures for the hours.
const MOST: Duration = Duration::from_secs(100 * 3_600);

/// Puts the course and the time of the active leg into those of the fields that show them.
pub(super) fn follow(data: &mut [Datum], now: Time, readings: &Readings<'_>, plan: &FlightPlan) {
    let here = Here {
        at: here(readings, now),
    };
    let east = variation(readings, now).valid();
    let course = plan.course(here.at, east);
    let left_nm = NavigationStatus::of(plan, here, east).ahead.distance_nm;
    let (_, speed) = track(readings, now);
    let time = left_nm
        .zip(speed.valid())
        .and_then(|(nm, speed)| time_enroute(nm, speed));
    for datum in data {
        match datum {
            Datum::DesiredTrack(degrees) => *degrees = course.and_then(|course| course.degrees),
            Datum::TimeEnroute(enroute) => *enroute = time,
            Datum::GroundSpeed(_) | Datum::Track(_) => {}
        }
    }
}

/// None for an aircraft that stands, and for a time that has no room.
fn time_enroute(nm: f64, speed: Knots) -> Option<Duration> {
    let time = Duration::try_from_secs_f64(nm / speed.0 * 3_600.0).ok();
    time.filter(|time| *time < MOST)
}
