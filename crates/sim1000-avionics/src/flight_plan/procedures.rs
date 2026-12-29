// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew does with the departure, the arrival and the approach of the plan.

use avionics_base::legs::Path;
use avionics_base::memory::Ident;
use avionics_base::navdata::{FixRole, ProcedureKind, ProcedureLeg};
use avionics_plan::{
    Direct, Here, LegId, LoadedProcedure, Part, PlanCommand, PlanEnd, PlanLeg, PlanRefusal,
    ProcedureName,
};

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

    /// Which approach it has: its airport, and what the crew calls it.
    pub(crate) fn approach(&self) -> Option<(Ident, ProcedureName)> {
        let approach = self.navigation.plan().procedure(ProcedureKind::Approach)?;
        Some((approach.airport, approach.title))
    }

    /// Puts a procedure into it, where it belongs, and in the place of one of that kind. The airport at its `end`
    /// comes with it if it is not there yet, and so does the runway from which a departure leads. With `flies` its
    /// approach begins at once: that is done too, or nothing is.
    pub(crate) fn load_procedure(
        &mut self,
        (procedure, end, legs): (LoadedProcedure, PlanEnd, &[ProcedureLeg]),
        flies: bool,
        here: Here,
    ) -> Result<(), PlanRefusal> {
        let begins_with_a_line = |leg: &ProcedureLeg| matches!(leg.leg.path(), Path::Course { .. });
        let is_somewhere = here.at.is_some() || self.reckoned().is_some();
        if flies && !is_somewhere && !legs.first().is_some_and(begins_with_a_line) {
            return Err(PlanRefusal::NoPosition);
        }
        let own = self.navigation.plan().destination();
        let is_there = own.is_some_and(|own| own.airport.ident == end.airport.ident);
        let departs = procedure.kind == ProcedureKind::Departure;
        let end = (departs || !is_there).then_some(end);
        let flown = |plan: &Self| plan.navigation.active().map(|active| active.leg().clone());
        let before = flown(self);
        self.navigation.load(here, procedure, end, legs)?;
        self.changes = self.changes.wrapping_add(1);
        if before != flown(self) {
            self.take_up();
        }
        self.settle(here.at);
        if flies {
            self.activate_approach(here)?;
        }
        Ok(())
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
