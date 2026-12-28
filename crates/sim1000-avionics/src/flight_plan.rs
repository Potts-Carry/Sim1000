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
    ActiveRemoved, DestinationLeg, Here, Inverting, MissedApproach, Part, PlanCommand, PlanLeg,
    PlanRefusal, PlanRules, ProcedureAirport, TurnedAirway, UnitNumber,
};

pub(crate) mod held;
pub(crate) mod phases;
pub(crate) mod underway;

pub use held::Held;
pub use phases::Phase;
pub use underway::Turns;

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
    turned_airway: TurnedAirway::BecomesPoints,
    // A departure holds the origin. That an arrival and an approach hold the destination is assumed.
    procedure_airport: ProcedureAirport::AtTheEnd,
    // A new approach takes the place of the old one, and its missed approach goes with that. The guide says
    // nothing of one that is flown. Basis: assumed.
    missed_approach: MissedApproach::GoesWithIt,
};

/// A flight plan of this deck, and the leg of it that is flown.
pub type Navigation = avionics_plan::Navigation<LEGS>;

/// How far magnetic north lies to the east of true north at a place, degrees. None where one goes by
/// true north, or where nobody knows it. A host gives it, as the model of the field is no part of this
/// logic.
#[derive(Debug, Clone, Copy)]
pub struct Variation(pub fn(LatLon) -> Option<f64>);

impl Variation {
    /// Known nowhere.
    const NOWHERE: Self = Self(|_| None);
}

impl Default for Variation {
    /// Known nowhere.
    fn default() -> Self {
        Self::NOWHERE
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
    /// How often a hand has changed the plan. The number that the core has for it goes on with another active
    /// leg too.
    changes: u32,
    /// By which its courses are told from magnetic north.
    pub(crate) variation: Variation,
    /// By which it goes from leg to leg.
    pub(crate) turns: Turns,
    /// The scale of the deviation, once the plan has been flown.
    scale: Option<phases::CourseScale>,
    /// The aircraft at the last step. None without a place, or a direction in which it moves.
    seen: Option<held::Seen>,
    /// The course that the crew has selected last.
    selected: Option<u16>,
}

impl Default for FlightPlan {
    /// Nothing is in it.
    fn default() -> Self {
        Self::NONE
    }
}

impl FlightPlan {
    /// Without a leg. As a constant it is written where it is to lie.
    pub(crate) const NONE: Self = Self {
        navigation: Navigation::new(RULES, UnitNumber::ONLY),
        changes: 0,
        variation: Variation::NOWHERE,
        turns: Turns::USUAL,
        scale: None,
        seen: None,
        selected: None,
    };

    pub(crate) const fn navigation(&self) -> &Navigation {
        &self.navigation
    }

    /// How often a hand has changed it. It begins again after the last number.
    pub(crate) const fn changes(&self) -> u32 {
        self.changes
    }

    /// Does what a hand asks for, with the aircraft `here`. True: that changed the plan.
    pub(crate) fn carry_out(
        &mut self,
        command: &PlanCommand,
        here: Here,
    ) -> Result<bool, PlanRefusal> {
        let outcome = carry_out(&mut self.navigation, command, &here)?;
        if outcome.plan_changed {
            self.changes = self.changes.wrapping_add(1);
        }
        if matches!(command, PlanCommand::Invert) {
            self.fly_back(here);
        }
        Ok(outcome.plan_changed)
    }

    /// Activates the plan that was turned round just now. The guide wants that for the way back to where
    /// the flight began, and does not say with which leg: the one that leads back from the point that was
    /// flown to, and the first one while none was. Basis: assumed.
    fn fly_back(&mut self, here: Here) {
        let legs = self.navigation.plan().legs();
        let next = match (self.navigation.active_place(), self.navigation.active()) {
            (Some(goal), _) => legs.get(goal.saturating_add(1)),
            // Direct to a point outside the plan.
            (None, Some(_)) => None,
            (None, None) => legs.iter().find(|leg| leg.part() != Part::Origin),
        };
        if let Some(id) = next.map(PlanLeg::id) {
            carry_out(&mut self.navigation, &PlanCommand::Activate(id), &here).ok();
        }
    }

    /// Takes everything out, and flies no leg any more.
    pub(crate) fn clear(&mut self) {
        // It is refused when nothing is there, and that is as good.
        let _refused = carry_out(&mut self.navigation, &PlanCommand::Clear, &Here::default());
    }
}

#[cfg(test)]
pub(crate) mod tests;
