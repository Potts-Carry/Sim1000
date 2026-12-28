// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What becomes of it when the crew confirms what it has entered or chosen in the flight plan.

use avionics_base::memory::Ident;
use avionics_base::navdata::NavDb;
use avionics_plan::{Here, LegId, PlanCommand, PlanRefusal};

use super::{PlanFault, PlanOption, PlanWork, Spot, Step};
use crate::flight_plan::FlightPlan;
use crate::plan_list::spots;
use crate::user_points::{MakeError, UserPoints};
use crate::waypoint::{Confirmed, Index, Waypoint};

impl PlanWork {
    /// Confirms what is entered or highlighted, with the aircraft `here`. A waypoint of the crew that is not
    /// there is made first, where the aircraft is; while that is not known none is made, which is assumed.
    /// A waypoint is looked for in the `database` too. Of several with one name the crew chooses.
    pub(crate) fn enter(
        &mut self,
        points: &mut UserPoints,
        plan: &mut FlightPlan,
        database: &dyn NavDb,
        here: Here,
    ) {
        if let Some(menu) = &self.menu {
            // It stays while nothing in it can be chosen.
            let (chosen, spot) = (menu.chosen(), self.spot(plan.navigation()));
            if let Some(option) = chosen.and_then(|label| PlanOption::of(label, spot)) {
                self.menu = None;
                self.ask(option);
            }
            return;
        }
        // The other display may have been first in this step.
        self.lose_entry(plan.navigation());
        if self.renew(Index::new(points, database, here.at)) {
            // The crew has not seen yet what it would confirm.
            return;
        }
        let spot = self.spot(plan.navigation());
        match core::mem::take(&mut self.step) {
            // One that is found by its name or its city is the one that is shown.
            Step::Entry(search, found) if !search.is_by_ident() => match found {
                Some(found) => self.insert(Some(&found.waypoint), spot, plan, here),
                None if search.may_be_there(Index::new(points, database, here.at)) => {
                    self.step = Step::Fault(PlanFault::DatabaseUnreadable);
                }
                None => self.step = Step::Entry(search, None),
            },
            Step::Entry(search, found) => {
                let ident = search.ident.ident();
                let index = Index::new(points, database, here.at);
                match index.confirm(ident, found.as_ref()) {
                    Confirmed::Another(found) => self.step = Step::Entry(search, Some(found)),
                    answer => self.follow(answer, ident, spot, plan, here),
                }
            }
            Step::Duplicates(all) => {
                let index = Index::new(points, database, here.at);
                match index.confirm_of(&all) {
                    Confirmed::Nobody => {}
                    answer => self.follow(answer, all.ident, spot, plan, here),
                }
            }
            Step::Make(ident, true) => {
                if let Some(at) = here.at {
                    match points.try_make(ident, at) {
                        Ok(()) => {
                            let made = points.get(ident).map(Waypoint::of_the_crew);
                            self.insert(made.as_ref(), spot, plan, here);
                        }
                        Err(MakeError::Full) => self.step = Step::Fault(PlanFault::UserPointsFull),
                        Err(MakeError::Exists) => {
                            self.step = Step::Fault(PlanFault::UserPointExists);
                        }
                        Err(MakeError::Invalid) => self.step = Step::Fault(PlanFault::Invalid),
                    }
                }
            }
            Step::Remove(id, _, true) => self.remove(id, plan, here),
            Step::Chosen(option, true) => self.carry_out(&option.command(), plan, here),
            Step::Make(..) | Step::Remove(..) | Step::Chosen(..) => {}
            Step::Fault(_) | Step::Modified | Step::Nothing => {}
        }
    }

    /// What an identifier leads to that the crew has confirmed.
    fn follow(
        &mut self,
        answer: Confirmed,
        ident: Ident,
        spot: Option<Spot>,
        plan: &mut FlightPlan,
        here: Here,
    ) {
        match answer {
            Confirmed::It(waypoint) => self.insert(Some(&waypoint), spot, plan, here),
            Confirmed::Several(all) => self.step = Step::Duplicates(all),
            Confirmed::Unreadable => self.step = Step::Fault(PlanFault::DatabaseUnreadable),
            Confirmed::Nobody if !ident.is_empty() => self.step = Step::Make(ident, true),
            Confirmed::Nobody | Confirmed::Another(_) => {}
        }
    }

    /// Puts this waypoint before the point at `spot`, where the cursor stays.
    fn insert(
        &mut self,
        waypoint: Option<&Waypoint>,
        spot: Option<Spot>,
        plan: &mut FlightPlan,
        here: Here,
    ) {
        let Some(waypoint) = waypoint else {
            return;
        };
        // It stays also where the crew has not turned it yet, or it would be on the new point in an empty plan.
        self.spot = spot;
        let before = match spot {
            Some(Spot::Leg(id)) => Some(id),
            Some(Spot::Room) | None => None,
        };
        let point = waypoint.point();
        self.carry_out(&PlanCommand::Insert { point, before }, plan, here);
        // A point that is refused adds no leg.
        let is_there = self.step == Step::Nothing;
        if let [_, second] = plan.navigation().plan().legs()
            && is_there
            && plan.navigation().active().is_none()
        {
            let id = second.id();
            self.carry_out(&PlanCommand::Activate(id), plan, here);
        }
    }

    /// Takes a leg out. The cursor goes to the line below, where the next one stands then.
    fn remove(&mut self, id: LegId, plan: &mut FlightPlan, here: Here) {
        let navigation = plan.navigation();
        let below = spots(navigation).skip_while(|spot| *spot != Spot::Leg(id));
        let next = below.take(2).last();
        self.carry_out(&PlanCommand::Remove(id), plan, here);
        if self.step == Step::Nothing {
            self.spot = next;
        }
    }

    fn carry_out(&mut self, command: &PlanCommand, plan: &mut FlightPlan, here: Here) {
        match plan.carry_out(command, here) {
            // One more, and not as many as there are: the other display may have changed it in this step too.
            Ok(true) => self.known = self.known.wrapping_add(1),
            Ok(false) => {}
            Err(PlanRefusal::Full) => self.step = Step::Fault(PlanFault::Full),
            Err(_) => self.step = Step::Fault(PlanFault::Invalid),
        }
    }
}
