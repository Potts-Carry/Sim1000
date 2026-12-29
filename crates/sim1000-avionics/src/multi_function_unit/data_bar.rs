// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the data bar says of the aircraft on its way along the active flight plan. All of it goes by the place of
//! the aircraft.
//!
//! While the crew selects the course that one is the desired track, as beside the compass, and the time is that to
//! the waypoint also with it behind. Basis of both: assumed.

use core::time::Duration;

use avionics_base::readings::{Knots, Readings};
use avionics_base::time::Time;

use crate::dead_reckoning::Placed;
use crate::flight_plan::FlightPlan;
use crate::multi_function_display::Datum;
use crate::setup::North;

/// The field has two figures for the hours.
const MOST: Duration = Duration::from_secs(100 * 3_600);

/// The same fields with what they say `now`, by this `north`.
pub(super) fn read<const FIELDS: usize>(
    fields: Placed<[Datum; FIELDS]>,
    now: Time,
    readings: &Readings<'_>,
    (plan, north): (&FlightPlan, North),
) -> Placed<[Datum; FIELDS]> {
    let (Placed::Measured(fields) | Placed::Reckoned(fields)) = fields;
    plan.whereabouts(now, readings).map(|ground| {
        let ground = ground.seen_from(north);
        let course = plan.course(ground.at, ground.east.valid(), north);
        let left = plan.navigation().to_active(ground.here());
        let time = left
            .and_then(|left| left.nm)
            .zip(ground.ground_speed.valid())
            .and_then(|(nm, speed)| time_enroute(nm, speed));
        fields.map(|field| match field {
            Datum::GroundSpeed(_) => Datum::GroundSpeed(ground.ground_speed),
            Datum::DesiredTrack(_) => Datum::DesiredTrack(course.and_then(|course| course.degrees)),
            Datum::Track(_) => Datum::Track(ground.track_shown()),
            Datum::TimeEnroute(_) => Datum::TimeEnroute(time),
        })
    })
}

/// None for an aircraft that stands, and for a time that has no room.
fn time_enroute(nm: f64, speed: Knots) -> Option<Duration> {
    let time = Duration::try_from_secs_f64(nm / speed.0 * 3_600.0).ok();
    time.filter(|time| *time < MOST)
}
