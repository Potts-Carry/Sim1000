// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The active flight plan: how much goes into it, and the rules by which this deck works it. The plan
//! itself is that of the core.
//!
//! Not here yet: whatever shows it or puts something into it, and the plan that comes back when the
//! aircraft still stands where it began.

use avionics_base::command::carry_out;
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

/// The plan of the deck. It is by far the largest part of it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct FlightPlan(Navigation);

impl Default for FlightPlan {
    /// Nothing is in it.
    fn default() -> Self {
        Self(Navigation::new(RULES, UnitNumber::ONLY))
    }
}

impl FlightPlan {
    pub(crate) const fn navigation(&self) -> &Navigation {
        &self.0
    }

    /// Takes everything out, and flies no leg any more.
    pub(crate) fn clear(&mut self) {
        // It is refused when nothing is there, and that is as good.
        let _refused = carry_out(&mut self.0, &PlanCommand::Clear, &Here::default());
    }
}

#[cfg(test)]
pub(crate) mod tests;
