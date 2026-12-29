// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the keys and the knob do that work the windows of the lower right corner.

use avionics_plan::Here;

use super::{Act, FlightUnit};
use crate::deck::Given;
use crate::direct_to::Around;
use crate::engine_strip::Counted;
use crate::user_page::here;

impl FlightUnit {
    /// Works the window that is open at the lower right, of which there is one at a time or none: the others
    /// do nothing then.
    pub(super) fn work_window(&mut self, act: Act, given: Given<'_>, counted: &mut Counted) {
        // A code that is being entered goes first, and a window stays then. That it is so with the digits of
        // the softkeys too is assumed: the guide says it below those of the knob.
        if matches!(act, Act::PushFms | Act::Clear) && self.transponder.cancel() {
            return;
        }
        let at = here(given.readings, given.now);
        if act == Act::DirectTo {
            self.turn_direct(given, counted);
            return;
        }
        if self.direct.is_open() && act != Act::FlightPlan {
            self.direct.work(act, &mut Around::of(given, counted));
            return;
        }
        if self.nearest.is_open() && act != Act::FlightPlan {
            self.taken = self.nearest.work(act, given.database);
            return;
        }
        let index = given.index(&counted.points, &counted.plan);
        let utility = &mut counted.utility;
        match act {
            Act::LargeFms(clicks) => {
                self.plan.large(clicks, counted.plan.navigation(), index);
                self.references.go(clicks, utility);
                self.alerts.turn(clicks, utility.messages());
            }
            Act::SmallFms(clicks) => {
                self.plan.small(clicks, counted.plan.navigation(), index);
                self.references.turn(clicks, utility, &mut counted.plan);
                self.alerts.turn(clicks, utility.messages());
            }
            Act::Enter => {
                self.references.enter(utility);
                let (points, plan) = (&mut counted.points, &mut counted.plan);
                self.plan.enter(points, plan, given.database, Here { at });
            }
            // That it closes the one of the plan where it has nothing else to do there is assumed.
            Act::Clear => {
                self.references.clear();
                if !self.plan.clear(counted.plan.navigation()) {
                    self.plan.leave();
                }
            }
            // Pressed again it closes the window. Basis: assumed, as with the softkeys of the others.
            Act::FlightPlan => {
                let opens = !self.plan.has_cursor() && !self.shown.is_unusual;
                self.close_windows();
                if opens {
                    self.plan.open();
                }
            }
            Act::PushFms => {
                self.references.close_menu();
                self.plan.close_menu();
            }
            _ => {}
        }
    }

    /// Opens the window for a direct course in the place of the others, or closes it. Basis of that: assumed,
    /// as with the flight plan.
    fn turn_direct(&mut self, given: Given<'_>, counted: &Counted) {
        let opens = !self.direct.is_open() && !self.shown.is_unusual;
        let leg = self.plan.leg(counted.plan.navigation());
        let database = given.database;
        let near = self.nearest.chosen(database);
        self.close_windows();
        if opens {
            self.direct.open(leg, near, &counted.plan, database);
        }
    }

    /// Closes whichever window of the lower right corner is open.
    pub(super) fn close_windows(&mut self) {
        self.alerts.close();
        self.references.close();
        self.plan.leave();
        self.direct.close();
        self.nearest.close();
    }

    /// The frequency that the crew has just taken over from a window, once.
    pub(crate) const fn take_frequency(&mut self) -> Option<u32> {
        self.taken.take()
    }
}
