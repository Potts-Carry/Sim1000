// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the hands of the crew do on the page with the stored flight plans.

use super::MultiFunctionUnit;
use crate::catalogue_page::CATALOGUE;
use crate::deck::{DeckError, Given};
use crate::engine_strip::{Counted, is_dark};
use crate::stored_plans::StoredPlans;
use crate::unit::Act;
use crate::user_page::is_on_ground;

impl MultiFunctionUnit {
    /// Works the page with the stored plans while it is open. False: the hand is for something else.
    pub(super) fn work_catalogue(
        &mut self,
        act: Act,
        given: Given<'_>,
        counted: &mut Counted,
        stored: Option<&mut StoredPlans>,
    ) -> Result<bool, DeckError> {
        let Some(stored) = stored.filter(|_| self.shown.page == CATALOGUE) else {
            return Ok(false);
        };
        if self.catalogue.look(stored, given.database, given.now) && act == Act::Enter {
            // The crew has not seen yet that there is nothing to confirm any more.
            return Ok(true);
        }
        if self.is_stored() {
            return self.work_stored(act, given, counted, stored);
        }
        if let Some(menu) = &self.shown.menu {
            let chosen = menu.chosen().filter(|_| act == Act::Enter);
            let on_ground = is_on_ground(given.readings, given.now);
            if chosen.is_some_and(|label| self.catalogue.choose(label, on_ground)) {
                self.shown.menu = None;
            }
            return Ok(act == Act::Enter);
        }
        match act {
            Act::PushFms => {
                self.catalogue.push();
                self.turned = None;
            }
            Act::LargeFms(clicks) | Act::SmallFms(clicks) if self.catalogue.is_working() => {
                self.catalogue.turn(clicks);
            }
            Act::Clear => {
                self.clear_held = Some(given.now);
                self.catalogue.clear();
            }
            Act::Enter => self.confirm_catalogue(given, counted, stored),
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Confirms what is highlighted there.
    pub(super) fn confirm_catalogue(
        &mut self,
        given: Given<'_>,
        counted: &mut Counted,
        stored: &mut StoredPlans,
    ) {
        let ground = counted.plan.whereabouts(given.now, given.readings);
        let here = ground.either().here();
        let on_ground = is_on_ground(given.readings, given.now);
        let active = &mut counted.plan;
        self.catalogue
            .enter(stored, active, (here, on_ground), given.database);
    }

    /// Stores the active flight plan if the crew has just confirmed that.
    pub(super) fn store_plan(&mut self, counted: &Counted, stored: Option<&mut StoredPlans>) {
        self.plan.store(&counted.plan, stored);
    }

    /// Shows the page with the stored plans, if it is open. A deck that has no memory for them leaves it empty.
    pub(crate) fn show_catalogue(
        &mut self,
        given: Given<'_>,
        counted: &Counted,
        stored: Option<&mut StoredPlans>,
    ) -> Result<(), DeckError> {
        (self.shown.catalogue, self.shown.stored) = (None, None);
        let mut stored = stored;
        self.trip
            .look(counted, stored.as_deref_mut(), (given.database, given.now));
        let Some(stored) = stored.filter(|_| self.shown.page == CATALOGUE) else {
            return Ok(());
        };
        self.catalogue.look(stored, given.database, given.now);
        if self.is_stored() {
            self.show_stored(given, counted, stored)?;
        }
        if !self.is_stored() {
            self.shown.catalogue = Some(self.catalogue.page(stored, is_dark(given.now)));
        }
        Ok(())
    }
}
