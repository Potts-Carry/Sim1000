// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A stored flight plan in the place of the active one.

use avionics_plan::{Here, Plan, PlanCommand, PlanLeg, PlanRefusal};

use super::{EnteredTemperature, FlightPlan, LEGS, carry_out};
use crate::approach_radio::ApproachEvent;
use crate::stored_plans::{PlanComment, StoredFault, StoredPlans};
use crate::waypoint::Index;

impl FlightPlan {
    /// Flies the plan at `place` in the place of the one that was there, turned round if it is to be, with the
    /// aircraft `here`, measured or reckoned. The stored one stays as it is. When it is refused, the active one does.
    ///
    /// The guide does not say which leg is flown then: that between the first two points, or a later one where the
    /// aircraft has the end of that behind it. Basis: assumed, as when the active plan is turned round, and also that
    /// the radios are tuned for its approach then.
    pub(crate) fn fly_stored(
        &mut self,
        stored: &mut StoredPlans,
        (place, is_turned): (usize, bool),
        here: Here,
        index: Index<'_>,
    ) -> Result<(), StoredFault> {
        let comment = stored.name(place).map(|name| name.comment);
        let plan = stored.take_out((place, is_turned), &mut self.numbers, index)?;
        self.fly(plan, comment.unwrap_or_default(), here)
    }

    /// Flies `plan` in the place of the one that was there, with what the crew has written about it.
    pub(super) fn fly(
        &mut self,
        plan: &Plan<LEGS>,
        comment: PlanComment,
        here: Here,
    ) -> Result<(), StoredFault> {
        let replaced = self.navigation.replace(plan);
        replaced.map_err(|_| StoredFault::Invalid)?;
        self.changes = self.changes.wrapping_add(1);
        self.comment = comment;
        // That was for the end of the other plan.
        self.entered = EnteredTemperature::NONE;
        if let [first, second, ..] = self.navigation.plan().legs() {
            let (from, to) = (first.known_end(), PlanLeg::id(second));
            carry_out(&mut self.navigation, &PlanCommand::Activate(to), &here).ok();
            if let Some(from) = from {
                self.take_up_at(from);
            }
        }
        self.take_up();
        self.settle(here.at);
        // An approach in it is loaded with it.
        self.event = Some(ApproachEvent::Loaded);
        Ok(())
    }

    /// Takes over `plan` with its comment to be looked at and changed, without a leg that is flown. None: a blank one.
    pub(crate) fn take(
        &mut self,
        plan: Option<&Plan<LEGS>>,
        comment: PlanComment,
    ) -> Result<(), PlanRefusal> {
        self.clear();
        self.comment = comment;
        self.changes = self.changes.wrapping_add(1);
        plan.map_or(Ok(()), |plan| self.navigation.replace(plan))
    }
}
