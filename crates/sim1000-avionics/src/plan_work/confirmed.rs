// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What becomes of it when the crew confirms what it has entered or chosen in the flight plan.

use avionics_base::memory::Ident;
use avionics_base::navdata::{NavPoint, PointKind};
use avionics_plan::{Here, LegId, PlanCommand, PlanRefusal};

use super::{PlanFault, PlanOption, PlanWork, Spot, Step};
use crate::flight_plan::FlightPlan;
use crate::plan_list::spots;
use crate::user_points::{MakeError, UserPoints};

impl PlanWork {
    /// Confirms what is entered or highlighted, with the aircraft `here`. A waypoint of the crew that is not
    /// there is made first, where the aircraft is; while that is not known none is made, which is assumed.
    pub(crate) fn enter(&mut self, points: &mut UserPoints, plan: &mut FlightPlan, here: Here) {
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
        let spot = self.spot(plan.navigation());
        match core::mem::take(&mut self.step) {
            Step::Entry(entry) => {
                let ident = entry.ident();
                if points.get(ident).is_some() {
                    self.insert(ident, spot, points, plan, here);
                } else if !ident.is_empty() {
                    self.step = Step::Make(ident, true);
                }
            }
            Step::Make(ident, true) => {
                if let Some(at) = here.at {
                    match points.try_make(ident, at) {
                        Ok(()) => self.insert(ident, spot, points, plan, here),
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

    /// Puts the waypoint of this name before the point at `spot`, where the cursor stays.
    fn insert(
        &mut self,
        ident: Ident,
        spot: Option<Spot>,
        points: &UserPoints,
        plan: &mut FlightPlan,
        here: Here,
    ) {
        let Some(point) = points.get(ident) else {
            return;
        };
        // It stays also where the crew has not turned it yet, or it would be on the new point in an empty plan.
        self.spot = spot;
        let before = match spot {
            Some(Spot::Leg(id)) => Some(id),
            Some(Spot::Room) | None => None,
        };
        let point = NavPoint::new(ident, PointKind::User, point.at);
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
