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
use crate::waypoint::Index;

/// Where the points of a stored plan are looked up. That needs no place of the aircraft.
pub(super) fn index<'a>(given: Given<'a>, counted: &'a Counted) -> Index<'a> {
    Index::new(&counted.points, given.database, None)
}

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
        if self
            .catalogue
            .look(stored, index(given, counted), given.now)
            && act == Act::Enter
        {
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
        let index = Index::new(&counted.points, given.database, None);
        let active = &mut counted.plan;
        self.catalogue
            .enter(stored, active, (here, on_ground), index);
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
        self.trip.look(
            counted,
            stored.as_deref_mut(),
            (index(given, counted), given.now),
        );
        let Some(stored) = stored.filter(|_| self.shown.page == CATALOGUE) else {
            return Ok(());
        };
        self.catalogue
            .look(stored, index(given, counted), given.now);
        if self.is_stored() {
            self.show_stored(given, counted, stored)?;
        }
        if !self.is_stored() {
            self.shown.catalogue = Some(self.catalogue.page(stored, is_dark(given.now)));
        }
        Ok(())
    }
}
