// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the hands of the crew do on the page with one stored flight plan.
//!
//! The cursor stands on the number of the plan at first, as in 02177-03b#fig-5-66, and from there the large ring
//! takes it to the name, to the list and back, which is assumed. In the list the crew works as in that of the
//! active plan. Every change is stored as soon as it is confirmed. A push of the knob takes the cursor away, with
//! whatever was not confirmed, and the next one leads back to the list of all plans.
//!
//! Not here yet: procedures and airways, and the menu, which offers those.

use avionics_base::time::Time;

use super::MultiFunctionUnit;
use crate::around::Around;
use crate::catalogue_page::{CATALOGUE, STORED};
use crate::deck::{DeckError, Given};
use crate::engine_strip::{Counted, is_dark};
use crate::plan_list::PlanList;
use crate::plan_work::PlanFault;
use crate::stored_plans::StoredPlans;
use crate::unit::Act;
use crate::user_page::here;
use crate::waypoint::Waypoint;

/// The softkey that opens an empty entry.
pub(super) const NEW_POINT: &str = "New WPT";

impl MultiFunctionUnit {
    /// Whether the page with one stored plan is open.
    pub(super) fn is_stored(&self) -> bool {
        self.shown.title == STORED
    }

    /// The name by which the page that is open has its menu.
    pub(super) fn menu_page(&self) -> &'static str {
        if self.is_stored() {
            STORED
        } else {
            self.shown.page
        }
    }

    /// Opens the plan that the crew has just chosen for that in the list.
    pub(super) fn open_stored(
        &mut self,
        now: Time,
        counted: &Counted,
        stored: Option<&mut StoredPlans>,
    ) -> Result<(), DeckError> {
        let Some((place, stored)) = self.catalogue.take_opens().zip(stored) else {
            return Ok(());
        };
        match stored.open(place, counted.plan.variation) {
            Ok(number) => {
                self.turned = None;
                self.catalogue.open(place, number);
                self.open(self.titled(STORED)?, now)
            }
            Err(fault) => {
                self.catalogue.refuse(fault);
                Ok(())
            }
        }
    }

    /// Goes back to the list, where the cursor stands on the plan.
    fn close_stored(&mut self, now: Time) -> Result<(), DeckError> {
        self.catalogue.close();
        self.open(self.titled(CATALOGUE)?, now)
    }

    /// Works the page. Without the plan that it had opened, which happens when the flight was taken back, the page
    /// closes, and the hand is lost. False: the hand is for something else.
    pub(super) fn work_stored(
        &mut self,
        act: Act,
        given: Given<'_>,
        counted: &mut Counted,
        stored: &mut StoredPlans,
    ) -> Result<bool, DeckError> {
        let Some(plan) = self.catalogue.opened.and_then(|it| stored.opened(it)) else {
            self.close_stored(given.now)?;
            return Ok(true);
        };
        if !self.plan.is_working() {
            self.plan.notice(plan);
        }
        if self.shown.menu.is_some() {
            return Ok(act == Act::Enter);
        }
        if act == Act::Clear {
            self.clear_held = Some(given.now);
        }
        match act {
            Act::LargeFms(_) | Act::SmallFms(_) | Act::Enter | Act::Clear
                if !self.catalogue.is_asking() =>
            {
                self.work_opened(act, given, counted, stored);
            }
            Act::LargeFms(clicks) | Act::SmallFms(clicks) => self.catalogue.turn(clicks),
            Act::Enter => self.confirm_catalogue(given, counted, stored),
            Act::Clear => self.catalogue.clear(),
            Act::PushFms if self.catalogue.is_asking() => self.catalogue.drop_unconfirmed(),
            Act::PushFms if self.plan.is_working() || self.catalogue.is_on_plan => {
                self.plan.leave();
                self.catalogue.is_on_plan = false;
            }
            Act::PushFms => self.close_stored(given.now)?,
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Works the list of the plan that is open, and stores what has become of it.
    fn work_opened(
        &mut self,
        act: Act,
        given: Given<'_>,
        counted: &mut Counted,
        stored: &mut StoredPlans,
    ) {
        let Some(plan) = self.catalogue.opened.and_then(|it| stored.opened(it)) else {
            return;
        };
        let measured = here(given.readings, given.now);
        let all = Around::of(given, counted);
        let active = all.plan;
        let mut around = Around {
            plan,
            active: Some(active),
            ..all
        };
        let work = &mut self.plan;
        let has_cursor = work.has_cursor();
        if matches!(act, Act::LargeFms(_) | Act::SmallFms(_)) {
            // Either ring brings it back that was pushed away, from the number as at first. Basis: assumed.
            self.catalogue.is_on_plan = true;
        }
        match act {
            Act::LargeFms(1..) if !has_cursor => work.open_at_comment(),
            Act::SmallFms(_) if !has_cursor => work.open(),
            Act::LargeFms(..=-1) if work.is_at_comment() => work.leave(),
            _ => {}
        }
        match act {
            // The first click leads from the number to the name.
            Act::LargeFms(clicks) if !has_cursor => {
                work.large(clicks.saturating_sub(1).max(0), &around);
            }
            Act::LargeFms(clicks) => work.large(clicks, &around),
            Act::SmallFms(clicks) => work.small(clicks, &around),
            Act::Enter => work.enter(&mut around, measured),
            _ => {
                work.clear(around.plan.navigation());
            }
        }
        if let Err(fault) = stored.write_opened() {
            self.plan.refuse(PlanFault::from(fault));
        }
    }

    /// The waypoint that is selected on the page, and not its leg: one of the active plan can have the same number.
    pub(super) fn selected_stored(
        &self,
        given: Given<'_>,
        stored: Option<&mut StoredPlans>,
    ) -> Option<Waypoint> {
        let plan = stored?.opened(self.catalogue.opened?)?;
        let (leg, waypoint) = self.plan.selected(plan.navigation());
        waypoint.or_else(|| {
            let to = plan.end_of(leg?)?;
            Some(Waypoint::of_the_database(&to.point, given.database))
        })
    }

    /// Shows the page.
    pub(super) fn show_stored(
        &mut self,
        given: Given<'_>,
        counted: &Counted,
        stored: &mut StoredPlans,
    ) -> Result<(), DeckError> {
        let Given { now, readings, .. } = given;
        let Some(plan) = self.catalogue.opened.and_then(|it| stored.opened(it)) else {
            return self.close_stored(now);
        };
        if self.plan.notice(plan) {
            self.shown.menu = None;
        }
        self.plan.renew(given.index(&counted.points, &counted.plan));
        let list = PlanList::now((plan, counted), readings, now, &self.plan);
        let at = self.catalogue.opened.and_then(|it| stored.opened_at(it));
        // A blank one is not there, and may have a comment all the same.
        let name = at.and_then(|(_, name)| name.copied());
        self.shown.plan = Some(PlanList {
            name: name.unwrap_or(list.name),
            ..list
        });
        let is_on_number = self.catalogue.is_on_plan && !self.plan.has_cursor();
        let is_lit = is_on_number && !is_dark(now);
        self.shown.stored = Some(self.catalogue.stored_page(is_lit));
        Ok(())
    }
}
