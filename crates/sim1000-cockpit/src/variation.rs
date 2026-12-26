// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The magnetic variation that every host gives the deck.

use sim1000_avionics::flight_plan::Variation;

/// How far magnetic north is from true north at any place, by the model that the simulator goes by and
/// for the same date, 2026.0. That the date fits another simulator as well is assumed.
#[must_use]
pub fn variation() -> Variation {
    // At the level of the sea: a point of a plan has no height, and the field hardly changes with it.
    Variation(|at| avionics_variation::east_deg(at, 0.0))
}

#[cfg(test)]
mod tests;
