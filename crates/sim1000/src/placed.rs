// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The colour of what goes by the place of the aircraft.

use sim_glass::Rgba8;
use sim1000_avionics::dead_reckoning::Placed;

use crate::colours::AMBER;

/// The value with its colour: the `usual` one, or that of caution while the place is only reckoned, as in
/// 02177-03b#fig-5-83.
pub(crate) fn coloured<T>(value: Placed<T>, usual: Rgba8) -> (T, Rgba8) {
    match value {
        Placed::Measured(value) => (value, usual),
        Placed::Reckoned(value) => (value, AMBER),
    }
}

#[cfg(test)]
mod tests;
