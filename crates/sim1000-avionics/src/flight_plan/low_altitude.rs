// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Whether the aircraft is lower than its approach allows at the final fix, on the leg to that.
//!
//! Not here yet: the terrain system, whose own alerts stand in the place of the sign while it works. What the
//! guide leaves open is assumed: PFD-295.

use core::time::Duration;

use avionics_base::navdata::{AltitudeLimit, FixRole, ProcedureKind};
use avionics_base::readings::{Feet, Readings};
use avionics_base::time::Time;
use avionics_plan::PlanLeg;

use super::{Approach, FlightPlan};
use crate::engine_strip::is_dark;

/// So many feet below the altitude at the final fix the aircraft is low.
const LOW_FT: f64 = 164.0;
/// So long the sign flashes when it comes.
const FLASHES: Duration = Duration::from_secs(5);

/// The least altitude that is published for the end of this leg, feet. None where there is only a highest one.
pub(super) fn least_ft(leg: &PlanLeg) -> Option<f64> {
    match leg.leg().altitude? {
        AltitudeLimit::At(ft) | AltitudeLimit::AtOrAbove(ft) | AltitudeLimit::Between(ft, _) => {
            Some(ft)
        }
        AltitudeLimit::AtOrBelow(_) => None,
    }
}

impl FlightPlan {
    /// Looks how the aircraft lies to the altitude at the final fix, with this `altitude` above the sea. There is
    /// none while satellites do not tell its place, as they do not guide it then.
    pub(super) fn watch_altitude(
        &mut self,
        now: Time,
        readings: &Readings<'_>,
        altitude: Option<Feet>,
    ) {
        let airframe = readings.airframe.map(|told| told.read_at(now));
        let on_ground = airframe.unwrap_or_default().on_ground.known();
        let lowest = self
            .lowest_at_final_fix()
            .filter(|_| on_ground != Some(true));
        let is_low = altitude
            .zip(lowest)
            .is_some_and(|(is, lowest)| lowest - is.0 >= LOW_FT);
        self.low_since = is_low.then(|| self.low_since.unwrap_or(now));
    }

    /// The least altitude at the final fix, feet, while the leg to that is flown on an approach by satellite with a
    /// path down. The published one counts, whatever the crew has entered there.
    fn lowest_at_final_fix(&self) -> Option<f64> {
        let leg = self.navigation.active()?.leg();
        let approach = self
            .navigation
            .plan()
            .procedure(ProcedureKind::Approach)?
            .guidance;
        let has_path = Approach::of(approach).is_some_and(Approach::has_path_down);
        if leg.role() != FixRole::Final || !has_path {
            return None;
        }
        least_ft(leg)
    }

    /// Whether the sign for that is there `now`. While it flashes it is not in one half of the time.
    pub(crate) fn has_low_sign(&self, now: Time) -> bool {
        self.low_since.is_some_and(|since| {
            let flashes = now.since(since).is_some_and(|time| time < FLASHES);
            !(flashes && is_dark(now))
        })
    }
}
