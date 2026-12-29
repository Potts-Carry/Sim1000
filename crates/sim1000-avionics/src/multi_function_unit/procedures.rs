// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew does in the window with the procedures.

use super::MultiFunctionUnit;
use crate::around::Around;
use crate::deck::Given;
use crate::engine_strip::Counted;
use crate::softkeys::levels::Row;
use crate::unit::Act;

impl MultiFunctionUnit {
    /// Works the window: its key opens and closes it, and while it is open it has the knob for the pages and the
    /// keys beside that. False: the hand is for something else, which closes the window if it opens another one.
    pub(super) fn work_procedures(
        &mut self,
        act: Act,
        given: Given<'_>,
        counted: &mut Counted,
    ) -> bool {
        match act {
            Act::Procedures => self.turn_procedures(counted),
            _ if !self.procedures.is_open() => return false,
            Act::LargeFms(_) | Act::SmallFms(_) | Act::PushFms | Act::Enter | Act::Menu => {
                self.procedures.work(act, &mut Around::of(given, counted));
            }
            Act::Clear => {
                self.clear_held = Some(given.now);
                self.procedures.work(act, &mut Around::of(given, counted));
            }
            // Its row is blank.
            Act::Softkey(_) => {}
            Act::DirectTo => {
                self.procedures.close();
                return false;
            }
            _ => return false,
        }
        true
    }

    /// Opens the window over the page, and closes one that is open. What the page asks with its own menu or window
    /// goes, as with the one for a direct course.
    fn turn_procedures(&mut self, counted: &Counted) {
        if self.procedures.is_open() {
            self.procedures.close();
            return;
        }
        self.direct.close();
        self.close_questions();
        self.procedures.open(&counted.plan);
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
    }

    /// The labels of the softkeys. There are none while the window is open: 02177-03b#fig-5-68.
    pub(super) fn labels(&self, row: Row) -> Row {
        if self.procedures.is_open() {
            return Row::default();
        }
        row
    }
}
