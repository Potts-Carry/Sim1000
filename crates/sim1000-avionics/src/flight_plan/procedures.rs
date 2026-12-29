// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew does with the departure, the arrival and the approach of the plan.

use avionics_base::legs::Path;
use avionics_base::navdata::FixRole;
use avionics_plan::{Direct, Here, LegId, Part, PlanCommand, PlanLeg, PlanRefusal};

use super::FlightPlan;

/// The leg to the final fix, where one can fly along it: it is a line, and no point at which the approach begins.
fn is_final(leg: &&PlanLeg) -> bool {
    leg.role() == FixRole::Final && !matches!(leg.leg().path(), Path::Start)
}

impl FlightPlan {
    /// The legs of its approach that lead to the runway.
    fn approach_legs(&self) -> impl Iterator<Item = &PlanLeg> {
        let legs = self.navigation.plan().part(Part::Approach).iter();
        legs.filter(|leg| !leg.role().is_missed())
    }

    /// Whether it has an approach that can be flown from its first waypoint.
    pub(crate) fn has_approach(&self) -> bool {
        self.approach_legs().next().is_some()
    }

    /// Whether its approach has a leg that leads in to the final fix.
    pub(crate) fn has_final_leg(&self) -> bool {
        self.approach_legs().any(|leg| is_final(&leg))
    }

    /// Whether its approach is flown, with the missed approach point still ahead.
    pub(crate) fn is_on_approach(&self) -> bool {
        let active = self.navigation.active_place();
        let leg = active.and_then(|place| self.navigation.plan().legs().get(place));
        leg.is_some_and(|leg| leg.part() == Part::Approach && !leg.role().is_missed())
    }

    /// Flies its approach from the first waypoint, straight there from where the aircraft is `here`. One that
    /// begins with a course, as after vectors, begins with that. Basis of both: assumed.
    pub(crate) fn activate_approach(&mut self, here: Here) -> Result<(), PlanRefusal> {
        let first = self.approach_legs().next();
        let first = first.ok_or(PlanRefusal::NothingThere)?;
        let leg = first.id();
        let is_line = matches!(first.leg().path(), Path::Course { .. });
        let command = if is_line || first.ends_at().is_none() {
            PlanCommand::Activate(leg)
        } else {
            let direct = Direct::default();
            PlanCommand::DirectTo { leg, direct }
        };
        self.carry_out(&command, here).map(drop)
    }

    /// Flies the leg of its approach that leads in to the final fix.
    pub(crate) fn activate_final_leg(&mut self, here: Here) -> Result<(), PlanRefusal> {
        let leg: Option<LegId> = self.approach_legs().find(is_final).map(PlanLeg::id);
        let leg = leg.ok_or(PlanRefusal::NothingThere)?;
        self.carry_out(&PlanCommand::Activate(leg), here).map(drop)
    }
}
