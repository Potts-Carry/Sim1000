// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What becomes of it when the crew confirms something on the page.
//!
//! Only what the crew has seen is confirmed. The database is asked again each time, and may answer otherwise than
//! when it was shown: then the page shows that, and nothing is loaded.

use avionics_base::navdata::{ApproachGuidance, PointKind, ProcedureKind};
use avionics_plan::{PlanCommand, PlanLeg};

use super::open::Loading;
use super::{Cursor, Over, Trouble};
use crate::around::Around;
use crate::key_window::Goes;
use crate::waypoint::{Confirmed, Found, Search};

impl Loading {
    /// Confirms what the cursor stands on, and goes on to the next.
    pub(super) fn enter(&mut self, around: &mut Around<'_>) -> Goes {
        match self.over.take() {
            Some(Over::Monitoring { is_yes, flies } | Over::Obstacles { is_yes, flies })
                if is_yes =>
            {
                return self.load(flies, around);
            }
            Some(_) => return Goes::On,
            None => {}
        }
        if core::mem::take(&mut self.has_menu) {
            if self.selection.is_some() {
                return self.ask(true, around);
            }
            return Goes::On;
        }
        if self.list.is_some() {
            self.accept_line(around);
            return Goes::On;
        }
        match self.cursor {
            Cursor::Airport => self.accept_airport(around),
            Cursor::Load => return self.ask(false, around),
            Cursor::Activate => return self.ask(true, around),
            _ => self.go_on(around),
        }
        Goes::On
    }

    /// Accepts the airport that is shown. An airport has its identifier for itself, so that no other one is asked for
    /// where a list has several.
    fn accept_airport(&mut self, around: &Around<'_>) {
        let index = around.index().of(PointKind::Airport);
        if !self.search.is_by_ident() {
            if self.airport.is_some() {
                self.go_on(around);
            } else if self.search.may_be_there(index) {
                self.over = Some(Over::Trouble(Trouble::Unreadable));
            }
            return;
        }
        let ident = self.search.ident.ident();
        match index.confirm(ident, self.airport.as_ref()) {
            Confirmed::It(_) => {
                self.search = Search::whole(Some(ident));
                self.go_on(around);
            }
            Confirmed::Another(found) => {
                self.airport = Some(found);
                self.forget();
            }
            Confirmed::Several(all) => {
                let nearest = all.chosen().copied().map(Found::alone);
                let is_shown =
                    self.airport.map(|found| found.waypoint) == nearest.map(|found| found.waypoint);
                self.airport = nearest;
                if is_shown {
                    self.search = Search::whole(Some(ident));
                    self.go_on(around);
                } else {
                    self.forget();
                }
            }
            Confirmed::Unreadable => self.over = Some(Over::Trouble(Trouble::Unreadable)),
            Confirmed::Nobody => {
                self.airport = None;
                self.forget();
            }
        }
    }

    /// Accepts the line that is highlighted, if the list is still the one that was shown.
    fn accept_line(&mut self, around: &Around<'_>) {
        let Some(shown) = self.list else {
            return;
        };
        let items = match self.items(self.cursor, around) {
            Ok(items) => items,
            Err(trouble) => {
                self.over = Some(Over::Trouble(trouble));
                return;
            }
        };
        let now = items.seen(shown.selected, shown.above);
        if now != shown {
            self.list = Some(now);
            if let Some(item) = now.chosen() {
                self.choose(item, around);
            }
            self.over = Some(Over::Trouble(Trouble::Changed));
            return;
        }
        if let Some(trouble) = self.fault {
            self.over = Some(Over::Trouble(trouble));
            return;
        }
        self.list = None;
        self.go_on(around);
    }

    /// Loads it, or asks first where the crew has to know something.
    fn ask(&mut self, flies: bool, around: &mut Around<'_>) -> Goes {
        let is_approach = self.kind == ProcedureKind::Approach;
        let guidance = match self.look_again(around) {
            Ok(whole) => is_approach.then_some(whole.procedure.guidance),
            Err(trouble) => {
                self.over = Some(Over::Trouble(trouble));
                return Goes::On;
            }
        };
        let is_yes = true;
        let question = match guidance {
            Some(
                ApproachGuidance::Ils
                | ApproachGuidance::Localizer
                | ApproachGuidance::Vor
                | ApproachGuidance::Ndb,
            ) => Over::Monitoring { is_yes, flies },
            Some(ApproachGuidance::Visual) => Over::Obstacles { is_yes, flies },
            _ => return self.load(flies, around),
        };
        self.over = Some(question);
        Goes::On
    }

    /// Puts it into the plan, and with `flies` begins the approach.
    pub(super) fn load(&mut self, flies: bool, around: &mut Around<'_>) -> Goes {
        match self.try_load(flies, around) {
            Ok(()) => Goes::Loaded,
            Err(trouble) => {
                self.over = Some(Over::Trouble(trouble));
                Goes::On
            }
        }
    }

    fn try_load(&mut self, flies: bool, around: &mut Around<'_>) -> Result<(), Trouble> {
        let whole = self.look_again(around)?;
        let had_way = around.plan.navigation().plan().legs().len() > 1;
        let to_load = (whole.procedure, whole.end, whole.legs.items());
        let loaded = around.plan.load_procedure(to_load, flies, around.here);
        loaded.map_err(|refusal| Trouble::of(refusal, self.kind))?;
        if around.is_flown() {
            self.hand_over(around);
            if self.kind == ProcedureKind::Departure && !had_way {
                begin(around);
            }
        }
        Ok(())
    }
}

/// Flies the first leg of a departure that has come into a plan in which there was none to fly, as in
/// 02177-03b#fig-5-69.
fn begin(around: &mut Around<'_>) {
    let navigation = around.plan.navigation();
    let first = navigation.plan().legs().get(1).map(PlanLeg::id);
    if let Some(first) = first.filter(|_| navigation.active().is_none()) {
        let command = PlanCommand::Activate(first);
        // What cannot be flown yet stays in the plan all the same.
        around.plan.carry_out(&command, around.here).ok();
    }
}
