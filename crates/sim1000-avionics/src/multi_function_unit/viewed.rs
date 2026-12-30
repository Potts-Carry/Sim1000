// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The pages with the departures, the arrivals and the approaches of an airport, to which softkeys lead from the page
//! of that airport: 02177-03b#s5-6-viewing-available-procedures-at-an-airport.
//!
//! Not here yet: the preview on the map, and that the page can be seen behind a window.

use avionics_base::navdata::ProcedureKind;

use super::MultiFunctionUnit;
use crate::around::Around;
use crate::deck::{DeckError, Given};
use crate::engine_strip::Counted;
use crate::key_window::{Goes, KeyWork};
use crate::pages::{Group, PagesError, Title, titles};
use crate::unit::Act;

/// The page of the airport, whose titles these are.
const AIRPORT: &str = "Airport Information";

/// What is looked at under this title.
fn kind_of(title: &str) -> Option<ProcedureKind> {
    Some(match title {
        "Departure Information" => ProcedureKind::Departure,
        "Arrival Information" => ProcedureKind::Arrival,
        "Approach Information" => ProcedureKind::Approach,
        _ => return None,
    })
}

impl MultiFunctionUnit {
    /// Whether one of these pages is open.
    pub(super) fn has_procedures(&self) -> bool {
        kind_of(self.shown.title).is_some()
    }

    /// The title that the softkey with this label brings on the page of an airport. What there is not yet has none.
    pub(super) fn led_by(&self, label: &str) -> Result<Option<Title<'static>>, PagesError> {
        if self.shown.page != AIRPORT {
            return Ok(None);
        }
        let is_installed = self.installed();
        let is_there = |one: &Title<'_>| {
            let is_known = one.title == AIRPORT || kind_of(one.title).is_some();
            is_known && one.softkey == Some(label) && one.needs.is_none_or(&is_installed)
        };
        let is_it = |one: &Result<Title<'_>, _>| one.as_ref().map_or(true, is_there);
        titles()?.find(is_it).transpose()
    }

    /// Whether that softkey brings something. A table that cannot be read is told when it is pressed.
    pub(super) fn leads(&self, label: &str) -> bool {
        self.led_by(label).is_ok_and(|title| title.is_some())
    }

    /// Opens what belongs to the title that is shown, with the airport of the page before, and closes what does not.
    pub(super) fn view_procedures(&mut self, given: Given<'_>, counted: &mut Counted) {
        let kind = kind_of(self.shown.title);
        let is_open = match (&self.key, kind) {
            (KeyWork::Viewed(page), Some(kind)) => page.kind() == kind,
            (KeyWork::Viewed(_), None) => {
                self.key.close();
                return;
            }
            // A window with a key of its own stands in the place of it.
            (KeyWork::Direct(_) | KeyWork::Procedures(_), _) => true,
            (KeyWork::Closed, _) => false,
        };
        let Some(kind) = kind.filter(|_| !is_open) else {
            return;
        };
        let north = counted.setup.units.north;
        self.waypoints
            .follow(self.shown.title, given, &counted.plan, north);
        let airport = self.waypoints.chosen(&counted.plan, given.database);
        self.key.view(kind, airport, &Around::of(given, counted));
    }

    /// Works such a page. False: the hand is for something else.
    pub(super) fn work_viewed(
        &mut self,
        act: Act,
        given: Given<'_>,
        counted: &mut Counted,
    ) -> Result<bool, DeckError> {
        let Some(page) = self.key.viewed() else {
            return Ok(false);
        };
        if let Some(menu) = &self.shown.menu {
            let is_loaded = menu.chosen().is_some_and(|label| page.offers(label));
            if act != Act::Enter || !is_loaded {
                return Ok(false);
            }
            self.shown.menu = None;
            let kind = page.kind();
            if page.load_viewed(&mut Around::of(given, counted)) == Goes::Loaded {
                self.go_to_first(Group::FlightPlan, given.now)?;
                self.plan.open_loaded(kind, counted.plan.navigation());
            }
            return Ok(true);
        }
        match act {
            Act::PushFms => {
                self.turned = None;
                if !page.push() {
                    // The airport from before stands there again.
                    self.key.close();
                }
            }
            Act::Menu => {
                page.drop_unconfirmed();
                return Ok(false);
            }
            _ if page.takes(act) => {
                let before = page.confirmed();
                page.work(act, &mut Around::of(given, counted));
                let airport = page.confirmed().filter(|_| page.confirmed() != before);
                if act == Act::Clear {
                    self.clear_held = Some(given.now);
                }
                if let Some(airport) = airport {
                    self.waypoints.choose(airport, &counted.plan);
                }
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}
