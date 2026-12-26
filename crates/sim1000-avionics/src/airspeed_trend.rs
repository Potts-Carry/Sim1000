// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Where the airspeed goes to.

use core::time::Duration;

use avionics_base::readings::{AirData, Knots, Message, UnitKind};
use avionics_base::step::{Rate, Tick};

/// How far ahead the trend looks: 02177-03b#s2-1-airspeed-indicator.
const AHEAD_S: f64 = 6.0;
/// The time over which the acceleration is smoothed. Basis: assumed.
const OVER: Duration = Duration::from_secs(1);
/// The smallest trend that is one. Basis: assumed.
const LEAST_KT: f64 = 1.0;

/// What the trend is worked out from. Only the one display has it, so it begins anew with its power.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct AirspeedTrend(Rate);

impl Default for AirspeedTrend {
    fn default() -> Self {
        Self(Rate::new().smoothed(OVER))
    }
}

impl AirspeedTrend {
    /// How much faster the aircraft will be in six seconds. None while the airspeed stays, and while the
    /// acceleration is not known.
    pub(crate) fn step(&mut self, tick: &Tick, air: &[Message<AirData>]) -> Option<Knots> {
        // The display goes by the first unit, and so does its trend.
        let its = air.iter().find(|told| {
            let unit = told.from().unit();
            unit.kind == UnitKind::AirData && unit.number == 1
        });
        let Some(told) = its else {
            *self = Self::default();
            return None;
        };
        let speed = |air: AirData| air.airspeed.valid().map(|speed| speed.0);
        let change = self.0.step(tick, told, speed)? * AHEAD_S;
        (change.abs() >= LEAST_KT).then_some(Knots(change))
    }
}

#[cfg(test)]
mod tests;
