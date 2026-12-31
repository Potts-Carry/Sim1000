// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew does with the departure, the arrival and the approach of the plan.

use avionics_base::command::can;
use avionics_base::legs::Path;
use avionics_base::memory::Ident;
use avionics_base::navdata::{FixRole, NavDb, ProcedureKind, ProcedureLeg};
use avionics_plan::{
    Direct, Here, LegId, LoadedProcedure, Part, PlanCommand, PlanEnd, PlanLeg, PlanRefusal,
    ProcedureName,
};

use super::FlightPlan;
use super::localizer::Handover;
use crate::approach_radio::{self, ApproachEvent};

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

    /// Whether the missed approach can be activated manually: GPS is the active source, the active
    /// leg is on the approach at or after the FAF (or MAP when there is no FAF) and not already
    /// missed, and the plan accepts `GoMissed` (`PRC-093`).
    pub(crate) fn can_go_missed(&self, by_satellites: bool) -> bool {
        if !by_satellites
            || can(&self.navigation, &PlanCommand::GoMissed, &Here::default()).is_err()
        {
            return false;
        }
        let plan = self.navigation.plan();
        let find = |role| plan.legs().iter().position(|leg| leg.role() == role);
        let Some(end) = find(FixRole::MissedApproachPoint) else {
            return false;
        };
        let first = find(FixRole::Final).unwrap_or(end);
        let Some(active) = self.navigation.active_place() else {
            return false;
        };
        (first..=end).contains(&active)
            && plan
                .legs()
                .get(active)
                .is_some_and(|leg| leg.part() == Part::Approach && !leg.role().is_missed())
    }

    /// Activates the missed approach (`PRC-092`).
    pub(crate) fn activate_missed(&mut self, here: Here) -> Result<(), PlanRefusal> {
        self.carry_out(&PlanCommand::GoMissed, here).map(|_| ())
    }

    /// Which approach it has: its airport, and what the crew calls it.
    pub(crate) fn approach(&self) -> Option<(Ident, ProcedureName)> {
        let approach = self.navigation.plan().procedure(ProcedureKind::Approach)?;
        Some((approach.airport, approach.title))
    }

    /// What has become of its approach since this was asked last, with the frequency for it in kilohertz. None: nothing,
    /// or no radio here can be tuned for that approach.
    pub(crate) fn take_event(&mut self, database: &dyn NavDb) -> Option<(ApproachEvent, u32)> {
        let event = self.event.take()?;
        let approach = self.navigation.plan().procedure(ProcedureKind::Approach)?;
        let station = approach_radio::station(database, &approach.airport, &approach.key);
        let station = station.ok().flatten();
        station.map(|station| (event, station.khz))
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
        let is_approach = procedure.kind == ProcedureKind::Approach;
        let end = (departs || !is_there).then_some(end);
        let flown = |plan: &Self| plan.navigation.active().map(|active| active.leg().clone());
        let before = flown(self);
        self.navigation.load(here, procedure, end, legs)?;
        self.changes = self.changes.wrapping_add(1);
        if before != flown(self) {
            self.take_up();
        }
        self.settle(here.at);
        if is_approach {
            self.event = Some(ApproachEvent::Loaded);
        }
        if flies {
            self.activate_approach(here)?;
        }
        Ok(())
    }

    /// Flies its approach from the first waypoint, straight there from where the aircraft is `here`. One that
    /// begins with a course, as after vectors, begins with that. Where that is the one to the final fix it is the same
    /// as the vectors to that course. Basis of all: assumed.
    pub(crate) fn activate_approach(&mut self, here: Here) -> Result<(), PlanRefusal> {
        let first = self.approach_legs().next();
        let first = first.ok_or(PlanRefusal::NothingThere)?;
        let leg = first.id();
        let is_line = matches!(first.leg().path(), Path::Course { .. });
        let is_vectored = is_line && is_final(&first);
        let command = if is_line || first.ends_at().is_none() {
            PlanCommand::Activate(leg)
        } else {
            let direct = Direct::default();
            PlanCommand::DirectTo { leg, direct }
        };
        self.begin(&command, here)?;
        if is_vectored {
            self.approach.handover = Handover::AtOnce(leg);
        }
        Ok(())
    }

    /// Flies the leg of its approach that leads in to the final fix.
    pub(crate) fn activate_final_leg(&mut self, here: Here) -> Result<(), PlanRefusal> {
        let leg: Option<LegId> = self.approach_legs().find(is_final).map(PlanLeg::id);
        let leg = leg.ok_or(PlanRefusal::NothingThere)?;
        self.begin(&PlanCommand::Activate(leg), here)?;
        self.approach.handover = Handover::AtOnce(leg);
        Ok(())
    }

    /// Flies its approach from the leg of that `command` on.
    fn begin(&mut self, command: &PlanCommand, here: Here) -> Result<(), PlanRefusal> {
        self.carry_out(command, here)?;
        self.event = Some(ApproachEvent::Activated);
        Ok(())
    }
}
