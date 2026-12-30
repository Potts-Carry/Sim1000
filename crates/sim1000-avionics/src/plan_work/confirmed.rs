// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What becomes of it when the crew confirms what it has entered or chosen in the flight plan.

use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_plan::{LegId, PlanCommand, PlanLeg, PlanRefusal};

use super::{PlanFault, PlanOption, PlanWork, Spot, Step};
use crate::around::Around;
use crate::flight_plan::FlightPlan;
use crate::plan_list::spots;
use crate::stored_plans::{StoredFault, StoredPlans};
use crate::submenu::Taken;
use crate::user_points::MakeError;
use crate::waypoint::{Confirmed, Waypoint};

impl PlanWork {
    /// Confirms what is entered or highlighted. A waypoint of the crew that is not there is made first, at the place
    /// where the aircraft was `measured`; while that is not known none is made, which is assumed. A waypoint is
    /// looked for in the database too. Of several with one name the crew chooses.
    pub(crate) fn enter(&mut self, around: &mut Around<'_>, measured: Option<LatLon>) {
        if let Some(menu) = &self.menu {
            // It stays while nothing in it can be chosen.
            let navigation = around.plan.navigation();
            let spot = self.spot(navigation);
            let option = |label| PlanOption::of(label, navigation, spot);
            let chosen = menu.chosen();
            if let Some(option) = chosen.and_then(option) {
                self.menu = None;
                self.ask(option);
            } else if chosen.is_some_and(|label| self.begin_along(label, navigation)) {
                self.menu = None;
            }
            return;
        }
        if self.has_lost_altitude(around.plan.navigation()) {
            return;
        }
        // The other display may have been first in this step, and the crew has not seen yet what it would confirm.
        if self.step != Step::Nothing && self.notice(around.plan) {
            return;
        }
        if self.renew(around.index()) {
            return;
        }
        let spot = self.spot(around.plan.navigation());
        match core::mem::take(&mut self.step) {
            // One that is found by its name or its city is the one that is shown.
            Step::Entry(search, found) if !search.is_by_ident() => match found {
                Some(found) => self.insert(&found.waypoint, spot, around),
                None if search.may_be_there(around.index()) => {
                    self.step = Step::Fault(PlanFault::DatabaseUnreadable);
                }
                None => self.step = Step::Entry(search, None),
            },
            Step::Entry(search, found) => {
                let ident = search.ident.ident();
                match around.index().confirm(ident, found.as_ref()) {
                    Confirmed::Another(found) => self.step = Step::Entry(search, Some(found)),
                    answer => self.follow(answer, ident, spot, around),
                }
            }
            Step::Lists(lists) => match lists.confirm(around) {
                Taken::It(listed) => self.insert(&listed.waypoint, spot, around),
                Taken::Nothing => self.step = Step::blank(),
                Taken::Changed(now) => self.step = Step::Lists(now),
            },
            Step::Duplicates(all) => match around.index().confirm_of(&all) {
                Confirmed::Nobody => {}
                answer => self.follow(answer, all.ident, spot, around),
            },
            Step::Make(ident, true) => match measured {
                Some(at) => self.make(ident, at, spot, around),
                None => self.step = Step::Fault(PlanFault::NoPosition),
            },
            Step::Comment(entry) => {
                if around.plan.rename(entry.comment()) {
                    self.known = self.known.wrapping_add(1);
                }
            }
            Step::Remove(id, _, true) => self.remove(id, around),
            Step::Altitude(id, step) => self.enter_altitude(id, step, around),
            Step::Along(entry) => self.enter_along(entry, around),
            Step::Chosen(option, true) => self.go_by(option, around),
            Step::Down(id, _, true) => self.goes_down = Some(id),
            Step::Make(..) | Step::Remove(..) | Step::Chosen(..) | Step::Down(..) => {}
            Step::Fault(_) | Step::Modified | Step::Nothing => {}
        }
    }

    /// Makes a waypoint there and puts it into the plan.
    fn make(&mut self, ident: Ident, at: LatLon, spot: Option<Spot>, around: &mut Around<'_>) {
        self.step = match around.make(ident, at) {
            Ok(()) => {
                if let Some(made) = around.points.get(ident).map(Waypoint::of_the_crew) {
                    self.insert(&made, spot, around);
                }
                return;
            }
            Err(MakeError::Full) => Step::Fault(PlanFault::UserPointsFull),
            Err(MakeError::Exists) => Step::Fault(PlanFault::UserPointExists),
            Err(MakeError::Flown) => Step::Fault(PlanFault::NameFlown),
            Err(MakeError::Invalid) => Step::Fault(PlanFault::Invalid),
        };
    }

    /// What an identifier leads to that the crew has confirmed.
    fn follow(
        &mut self,
        answer: Confirmed,
        ident: Ident,
        spot: Option<Spot>,
        around: &mut Around<'_>,
    ) {
        match answer {
            Confirmed::It(waypoint) => self.insert(&waypoint, spot, around),
            Confirmed::Several(all) => self.step = Step::Duplicates(all),
            Confirmed::Unreadable => self.step = Step::Fault(PlanFault::DatabaseUnreadable),
            Confirmed::Nobody if !ident.is_empty() => self.step = Step::Make(ident, true),
            Confirmed::Nobody | Confirmed::Another(_) => {}
        }
    }

    /// Puts this waypoint before the point at `spot`, where the cursor stays. That from the line above a procedure it
    /// goes before the first point of that is assumed.
    fn insert(&mut self, waypoint: &Waypoint, spot: Option<Spot>, around: &mut Around<'_>) {
        // It stays also where the crew has not turned it yet, or it would be on the new point in an empty plan.
        self.spot = spot;
        let before = match spot {
            Some(Spot::Leg(id) | Spot::Altitude(id)) => Some(id),
            Some(Spot::Procedure(kind)) => {
                let its = around.plan.navigation().plan().part(kind.into());
                its.first().map(PlanLeg::id)
            }
            Some(Spot::Room | Spot::Comment) | None => None,
        };
        let point = waypoint.point();
        self.carry_out(&PlanCommand::Insert { point, before }, around);
        // A point that is refused adds no leg.
        if self.step != Step::Nothing {
            return;
        }
        around.recent.remember(*waypoint);
        let navigation = around.plan.navigation();
        if around.is_flown()
            && let [_, second] = navigation.plan().legs()
            && navigation.active().is_none()
        {
            let id = second.id();
            self.carry_out(&PlanCommand::Activate(id), around);
        }
    }

    /// Takes a leg out. The cursor goes to the line below, where the next one stands then.
    fn remove(&mut self, id: LegId, around: &mut Around<'_>) {
        let navigation = around.plan.navigation();
        let below = spots(navigation).skip_while(|spot| *spot != Spot::Leg(id));
        let next = below.take(2).last();
        self.carry_out(&PlanCommand::Remove(id), around);
        if self.step == Step::Nothing {
            self.spot = next;
        }
    }

    /// Does what the menu offers, once the crew has confirmed it.
    fn go_by(&mut self, option: PlanOption, around: &mut Around<'_>) {
        let command = match option {
            PlanOption::Activate(id) => PlanCommand::Activate(id),
            PlanOption::Invert => PlanCommand::Invert,
            PlanOption::Delete => PlanCommand::Clear,
            PlanOption::Remove(procedure) => PlanCommand::RemovePart(procedure.kind.into()),
            PlanOption::Store => {
                self.stores = true;
                return;
            }
        };
        self.carry_out(&command, around);
    }

    /// Stores the plan if the crew has just confirmed that, and says so where it cannot be.
    pub(crate) fn store(&mut self, plan: &FlightPlan, stored: Option<&mut StoredPlans>) {
        if !core::mem::take(&mut self.stores) {
            return;
        }
        let there = stored.ok_or(StoredFault::Invalid);
        if let Err(fault) = there.and_then(|there| there.store(plan)) {
            self.refuse(PlanFault::from(fault));
        }
    }

    pub(super) fn carry_out(&mut self, command: &PlanCommand, around: &mut Around<'_>) {
        match around.plan.carry_out(command, around.here) {
            // One more, and not as many as there are: the other display may have changed it in this step too.
            Ok(true) => self.known = self.known.wrapping_add(1),
            Ok(false) => {}
            Err(PlanRefusal::Full) => self.step = Step::Fault(PlanFault::Full),
            Err(_) => self.step = Step::Fault(PlanFault::Invalid),
        }
    }
}
