// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! How the aircraft of the demonstration moves. The same time, flown in the same way, always brings the same flight.

use std::time::Duration;

use avionics_afcs::demand::Commands;
use avionics_base::earth::{FEET_PER_NM, LatLon, wrap_360};

/// A leg of the flight: how long it lasts, seconds, how fast it turns to the right, degrees a second, and how fast
/// it climbs, feet a minute.
type Leg = [f64; 3];

/// What it flies again and again. It ends at the altitude with which it began and a quarter of a turn further, so that
/// after four times the air has carried it back to where it was: it can fly on for days and stays near its station.
const LEGS: [Leg; 9] = [
    [40.0, 0.0, 0.0],
    [30.0, 3.0, 0.0],
    [30.0, 0.0, 500.0],
    [30.0, -3.0, 500.0],
    [30.0, 0.0, 0.0],
    [40.0, 1.5, -500.0],
    [20.0, 0.0, -500.0],
    [10.0, 3.0, 0.0],
    [30.0, 0.0, 0.0],
];

/// Where, how high and on which true heading it begins.
const START: LatLon = LatLon::new(37.45, -122.6);
const ALTITUDE_FT: f64 = 4_200.0;
const HEADING_DEG: f64 = 40.0;
/// What the air says, and what is left of it over the ground.
const TRUE_AIRSPEED_KT: f64 = 118.0;
const AIRSPEED_KT: f64 = 110.0;
/// Where the wind comes from at the beginning, true, and how strong it is.
const WIND: [f64; 2] = [290.0, 18.0];
/// How long the wind takes to go round once, seconds. One that stayed would carry it away.
const WIND_ROUND_S: f64 = 3_600.0;
/// How soon it does what the leg wants, seconds.
const LAG_S: f64 = 2.5;
const STANDARD_GRAVITY_FT_S2: f64 = 32.174;
/// How soon it has the bank and the pitch that the autopilot wants, seconds.
const FOLLOWS_S: f64 = 0.8;
/// How fast the servos bank it at the most, degrees a second.
const ROLLS_DEG_S: f64 = 5.0;
/// No servo holds it steeper than this, up or down: beyond it the aircraft would no longer fly as it does here.
const STEEPEST_DEG: f64 = 12.0;
/// Its attitude in level flight, nose up.
const LEVEL_DEG: f64 = 2.0;
/// No step is longer than this, so that a computer that stood still brings no leap.
const LONGEST_S: f64 = 1.0;

/// The flight up to now.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Flight {
    clock: Duration,
    /// How long it has moved, seconds. A computer that slept has missed nothing of the leg.
    moved_s: f64,
    /// Where it is.
    pub(super) place: LatLon,
    /// Above the sea.
    pub(super) altitude_ft: f64,
    /// From true north.
    pub(super) heading_deg: f64,
    /// To the right, degrees a second.
    pub(super) turn: f64,
    pub(super) climb_ft_min: f64,
    /// Over the ground, from true north, and knots.
    pub(super) track_deg: f64,
    pub(super) ground_speed_kt: f64,
    /// What the autopilot wants while it flies.
    follows: Option<Commands>,
}

impl Flight {
    pub(super) fn new() -> Self {
        let mut flight = Self {
            clock: Duration::ZERO,
            moved_s: 0.0,
            place: START,
            altitude_ft: ALTITUDE_FT,
            heading_deg: HEADING_DEG,
            turn: 0.0,
            climb_ft_min: 0.0,
            track_deg: 0.0,
            ground_speed_kt: 0.0,
            follows: None,
        };
        flight.drift();
        flight
    }

    /// How long it has flown.
    pub(super) const fn clock(&self) -> Duration {
        self.clock
    }

    /// From now on the autopilot flies it, or nobody does and it goes on with its own turns and climbs.
    pub(super) const fn follow(&mut self, wants: Option<Commands>) {
        self.follows = wants;
    }

    /// Flies on for so long.
    pub(super) fn go_on(&mut self, for_: Duration) {
        self.clock = self.clock.saturating_add(for_);
        let seconds = for_.as_secs_f64().min(LONGEST_S);
        self.moved_s += seconds;
        if let Some(wants) = self.follows {
            self.go_after(wants, seconds);
        } else {
            let [_, turn, climb] = leg(self.moved_s);
            let part = 1.0 - (-seconds / LAG_S).exp();
            self.turn += (turn - self.turn) * part;
            self.climb_ft_min += (climb - self.climb_ft_min) * part;
        }
        self.heading_deg = wrap_360(self.heading_deg + self.turn * seconds);
        // There is no ground in this flight but the sea.
        self.altitude_ft = (self.altitude_ft + self.climb_ft_min * seconds / 60.0).max(0.0);
        self.drift();
        let miles = self.ground_speed_kt * seconds / 3_600.0;
        self.place = self.place.moved(self.track_deg, miles);
    }

    /// Brings it nearer to the bank and the pitch that are wanted, as far as the servos do in so many seconds.
    fn go_after(&mut self, wants: Commands, seconds: f64) {
        let part = 1.0 - (-seconds / FOLLOWS_S).exp();
        let most = ROLLS_DEG_S * seconds;
        let bank = self.bank_deg();
        let bank = bank + ((wants.roll_deg - bank) * part).clamp(-most, most);
        let ft_s = TRUE_AIRSPEED_KT * FEET_PER_NM / 3_600.0;
        self.turn = (STANDARD_GRAVITY_FT_S2 * bank.to_radians().tan() / ft_s).to_degrees();
        let pitch = self.pitch_deg();
        let pitch = pitch + (wants.pitch_deg.clamp(-STEEPEST_DEG, STEEPEST_DEG) - pitch) * part;
        let ft_min = TRUE_AIRSPEED_KT * FEET_PER_NM / 60.0;
        self.climb_ft_min = ft_min * (pitch - LEVEL_DEG).to_radians().sin();
    }

    /// Works out how it goes over the ground.
    fn drift(&mut self) {
        let [from, wind] = WIND;
        let from = from + 360.0 * self.moved_s / WIND_ROUND_S;
        let [air, blown] =
            [(self.heading_deg, TRUE_AIRSPEED_KT), (from + 180.0, wind)].map(|(deg, speed)| {
                let (east, north) = deg.to_radians().sin_cos();
                [east * speed, north * speed]
            });
        let [east, north] = [air[0] + blown[0], air[1] + blown[1]];
        self.track_deg = wrap_360(east.atan2(north).to_degrees());
        self.ground_speed_kt = east.hypot(north);
    }

    /// Right wing down, as a turn without slip has it.
    pub(super) fn bank_deg(&self) -> f64 {
        let ft_s = TRUE_AIRSPEED_KT * FEET_PER_NM / 3_600.0;
        let across = ft_s * self.turn.to_radians() / STANDARD_GRAVITY_FT_S2;
        across.atan().to_degrees()
    }

    /// Nose up.
    pub(super) fn pitch_deg(&self) -> f64 {
        let ft_min = TRUE_AIRSPEED_KT * FEET_PER_NM / 60.0;
        LEVEL_DEG + (self.climb_ft_min / ft_min).asin().to_degrees()
    }

    /// Knots: it gets a little slower as it climbs.
    pub(super) fn airspeed_kt(&self) -> f64 {
        AIRSPEED_KT - self.climb_ft_min / 100.0
    }
}

/// The leg after so many seconds.
fn leg(seconds: f64) -> Leg {
    let whole: f64 = LEGS.iter().map(|[lasts, ..]| lasts).sum();
    let mut left = seconds.rem_euclid(whole);
    let its = LEGS.iter().find(|[lasts, ..]| {
        let is_here = left < *lasts;
        left -= lasts;
        is_here
    });
    its.copied().unwrap_or_default()
}

#[cfg(test)]
mod tests;
