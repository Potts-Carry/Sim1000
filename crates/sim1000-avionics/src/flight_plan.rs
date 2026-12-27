// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The active flight plan: how much goes into it, and the rules by which this deck works it. The plan
//! itself is that of the core.
//!
//! Not here yet: the plan that comes back when the
//! aircraft still stands where it began.

use avionics_base::command::carry_out;
use avionics_base::earth::LatLon;
use avionics_plan::{
    ActiveRemoved, DestinationLeg, Here, Inverting, PlanCommand, PlanRules, ProcedureAirport,
    UnitNumber,
};

/// The most points of a plan, those of airways and procedures among them. The core counts legs, and
/// that each point is a leg is derived.
pub const LEGS: usize = 100;

/// The rules in which decks differ.
pub const RULES: PlanRules = PlanRules {
    // The airport is flown over, and the approach follows it.
    destination: DestinationLeg::StaysBeforeApproach,
    active_removed: ActiveRemoved::DirectToIt,
    // The guide says that the order is reversed, and nothing of procedures, which lead one way only.
    // Basis: assumed.
    inverting: Inverting::LeavesThemOut,
    // A departure holds the origin. That an arrival and an approach hold the destination is assumed.
    procedure_airport: ProcedureAirport::AtTheEnd,
};

/// A flight plan of this deck, and the leg of it that is flown.
pub type Navigation = avionics_plan::Navigation<LEGS>;

/// How far magnetic north lies to the east of true north at a place, degrees. None where one goes by
/// true north, or where nobody knows it. A host gives it, as the model of the field is no part of this
/// logic.
#[derive(Debug, Clone, Copy)]
pub struct Variation(pub fn(LatLon) -> Option<f64>);

impl Default for Variation {
    /// Known nowhere.
    fn default() -> Self {
        Self(|_| None)
    }
}

impl PartialEq for Variation {
    fn eq(&self, other: &Self) -> bool {
        core::ptr::fn_addr_eq(self.0, other.0)
    }
}

/// The plan of the deck.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct FlightPlan {
    navigation: Navigation,
    /// By which its courses are told from magnetic north.
    pub(crate) variation: Variation,
}

impl Default for FlightPlan {
    /// Nothing is in it.
    fn default() -> Self {
        Self {
            navigation: Navigation::new(RULES, UnitNumber::ONLY),
            variation: Variation::default(),
        }
    }
}

impl FlightPlan {
    pub(crate) const fn navigation(&self) -> &Navigation {
        &self.navigation
    }

    /// For the hands that change it.
    pub(crate) const fn navigation_mut(&mut self) -> &mut Navigation {
        &mut self.navigation
    }

    /// Takes everything out, and flies no leg any more.
    pub(crate) fn clear(&mut self) {
        // It is refused when nothing is there, and that is as good.
        let _refused = carry_out(&mut self.navigation, &PlanCommand::Clear, &Here::default());
    }
}

#[cfg(test)]
pub(crate) mod tests;
