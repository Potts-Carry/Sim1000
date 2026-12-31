// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew does in the window with the procedures, and on the page to which that leads.

use avionics_base::navdata::ProcedureKind;

use super::MultiFunctionUnit;
use crate::around::Around;
use crate::checklist_page::CHECKLIST;
use crate::deck::{DeckError, Given, Lent};
use crate::engine_strip::Counted;
use crate::navigation_source::Source;
use crate::pages::Group;
use crate::procedure_loading::Loading;
use crate::softkeys::levels::{Look, Row, Softkey};
use crate::stored_plans::StoredPlans;
use crate::unit::Act;

/// The softkeys that lead to the page of each kind: 02177-03b#fig-5-68.
const KINDS: [(u8, &str, ProcedureKind); 3] = [
    (6, "DP", ProcedureKind::Departure),
    (7, "STAR", ProcedureKind::Arrival),
    (8, "APR", ProcedureKind::Approach),
];
/// The one that leaves the page.
const GO_BACK: u8 = 11;

/// The one that leads to the checklists.
const CHECKLISTS: u8 = 12;

/// The softkeys of the page for this `kind`, and whether there are checklists.
fn keys(kind: ProcedureKind, has_checklists: bool) -> Row {
    let key = |label, look, bar| {
        Some(Softkey {
            label,
            look,
            bar,
            choice: None,
        })
    };
    let mut row = Row::default();
    for (place, slot) in (1..=12_u8).zip(&mut row) {
        let leads = KINDS.iter().find(|(its, ..)| *its == place);
        *slot = match (leads, place) {
            (Some((_, label, its)), _) => key(label, Look::Plain, Some(*its == kind)),
            (None, GO_BACK) => key("Go Back", Look::Plain, None),
            (None, CHECKLISTS) if has_checklists => key(CHECKLIST, Look::Plain, None),
            (None, CHECKLISTS) => key(CHECKLIST, Look::Subdued, None),
            _ => None,
        };
    }
    row
}

impl MultiFunctionUnit {
    /// Works the window: its key opens and closes it, and while it is open it has the knob for the pages and the
    /// keys beside that. False: the hand is for something else, which closes the window if it opens another one.
    pub(super) fn work_procedures(
        &mut self,
        act: Act,
        given: Given<'_>,
        counted: &mut Counted,
        lent: Lent<'_>,
    ) -> Result<bool, DeckError> {
        match act {
            Act::Procedures => self.turn_procedures(counted),
            _ if !self.key.has_procedures() => return Ok(false),
            Act::LargeFms(_)
            | Act::SmallFms(_)
            | Act::PushFms
            | Act::Enter
            | Act::Menu
            | Act::Clear => {
                if act == Act::Clear {
                    self.clear_held = Some(given.now);
                }
                if let Some(number) = self.key.page().and_then(Loading::stored) {
                    self.work_loading_stored((act, number), given, counted, lent.stored);
                } else if let Some(kind) = self.key.work(act, &mut Around::of(given, counted)) {
                    // The plan with what is new in it: 02177-03b#fig-5-69.
                    self.go_to_first(Group::FlightPlan, given.now)?;
                    self.plan.open_loaded(kind, counted.plan.navigation());
                }
            }
            Act::Softkey(CHECKLISTS) if self.shown.has_checklists && self.has_keys() => {
                self.open_checklists(given.now, lent.checklists)?;
            }
            Act::Softkey(slot) => self.press_loading(slot, given, counted, lent.stored),
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Opens the window over the page, and closes one that is open. What the page asks with its own menu or window
    /// goes, as with the one for a direct course.
    fn turn_procedures(&mut self, counted: &Counted) {
        if self.key.has_procedures() {
            self.key.close();
            return;
        }
        self.close_questions();
        self.key.open_procedures(
            &counted.plan,
            counted.instruments.source() == Source::Satellites,
        );
    }

    /// Closes what the page asks or offers, for a window that comes over it.
    pub(super) fn close_questions(&mut self) {
        self.shown.menu = None;
        self.turned = None;
        self.plan.drop_unconfirmed();
        self.user.drop_unconfirmed();
        self.waypoints.drop_unconfirmed();
        self.setup.drop_unconfirmed();
        self.catalogue.drop_unconfirmed();
        self.trip.drop_unconfirmed();
        self.gps.drop_unconfirmed();
        self.checklists.drop_unconfirmed();
    }

    /// Whether the page on which a procedure is chosen has its softkeys now.
    fn has_keys(&self) -> bool {
        self.key.page().is_some_and(|page| !page.has_list())
    }

    /// The labels of the softkeys. There are none while the window is open, or a list on the page on which a procedure
    /// is chosen: 02177-03b#fig-5-68. Nor are there while the channels of the radios are chosen.
    pub(super) fn labels(&self, row: Row) -> Row {
        match self.key.page() {
            Some(loading) if !loading.has_list() => keys(loading.kind(), self.shown.has_checklists),
            None if !self.key.has_procedures() && !self.setup.is_at_the_channels() => row,
            _ => Row::default(),
        }
    }

    /// Presses a softkey of the page on which a procedure is chosen: it changes to another kind, or leaves the page.
    /// The other kind is for the same plan.
    fn press_loading(
        &mut self,
        slot: u8,
        given: Given<'_>,
        counted: &Counted,
        stored: Option<&mut StoredPlans>,
    ) {
        let Some(page) = self.key.page().filter(|page| !page.has_list()) else {
            return;
        };
        let number = page.stored();
        let kind = KINDS.iter().find(|(its, ..)| *its == slot);
        if let Some((_, _, kind)) = kind {
            let plan = number.map_or(Some(&counted.plan), |number| {
                stored?.opened(number).map(|plan| &*plan)
            });
            if let Some(plan) = plan {
                self.key.open_loading(*kind, (plan, number), given.database);
            }
        } else if slot == GO_BACK {
            self.key.close();
        }
    }
}
