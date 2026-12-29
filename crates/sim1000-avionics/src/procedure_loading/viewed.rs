// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page on which the procedures of an airport are looked at. Nothing is asked on it: what is chosen goes into the
//! active flight plan by the menu alone.

use avionics_base::navdata::ProcedureKind;

use super::Cursor;
use super::open::Loading;
use crate::around::Around;
use crate::key_window::Goes;
use crate::unit::Act;
use crate::waypoint::Waypoint;

/// What the menu of such a page has: 02177-03b#s5-6. There is nothing for an approach.
const fn option(kind: ProcedureKind) -> Option<&'static str> {
    match kind {
        ProcedureKind::Departure => Some("Load Departure"),
        ProcedureKind::Arrival => Some("Load Arrival"),
        ProcedureKind::Approach => None,
    }
}

impl Loading {
    /// The page with the first procedure of this `airport`, and without a cursor. That there is one at once is assumed.
    pub(crate) fn viewed(
        kind: ProcedureKind,
        airport: Option<Waypoint>,
        around: &Around<'_>,
    ) -> Self {
        let mut page = Self::at(kind, airport);
        (page.is_viewed, page.has_cursor) = (true, false);
        if page.airport.is_some() {
            match page.open_list(Cursor::Title, around) {
                Ok(_) => page.list = None,
                Err(trouble) => page.refuse(trouble),
            }
        }
        page
    }

    /// Whether the hand is for what the page shows. Without the cursor the knob turns to other pages.
    pub(crate) const fn takes(&self, act: Act) -> bool {
        match act {
            Act::LargeFms(_) | Act::SmallFms(_) => self.has_cursor,
            Act::Enter | Act::Clear => self.has_cursor || self.over.is_some(),
            _ => false,
        }
    }

    /// Pushes the knob: the cursor comes, or goes with the list that is open. False: letters were being entered and are
    /// not confirmed, so that the page has to begin again.
    pub(crate) fn push(&mut self) -> bool {
        self.has_cursor = !self.has_cursor;
        self.cursor = Cursor::Airport;
        self.drop_unconfirmed();
        self.search.is_whole()
    }

    /// What stands over the page goes.
    pub(crate) const fn drop_unconfirmed(&mut self) {
        (self.over, self.list) = (None, None);
    }

    /// The airport, unless letters are being entered.
    pub(crate) fn confirmed(&self) -> Option<Waypoint> {
        let found = self.airport.filter(|_| self.search.is_whole());
        found.map(|found| found.waypoint)
    }

    /// Whether the option of the menu with this label loads what the page shows, all of which can be read.
    pub(crate) fn offers(&self, label: &str) -> bool {
        let is_whole = self.selection.is_some() && self.fault.is_none();
        option(self.kind) == Some(label) && is_whole
    }

    /// Loads what the page shows into the active plan.
    pub(crate) fn load_viewed(&mut self, around: &mut Around<'_>) -> Goes {
        self.load(false, around)
    }
}
