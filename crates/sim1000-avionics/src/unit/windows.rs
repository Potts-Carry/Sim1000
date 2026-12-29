// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the keys and the knob do that work the windows of the lower right corner.

use super::{Act, FlightUnit};
use crate::around::Around;
use crate::deck::Given;
use crate::engine_strip::Counted;
use crate::transponder;
use crate::user_page::here;

impl FlightUnit {
    /// Works the window that is open at the lower right, of which there is one at a time or none: the others
    /// do nothing then.
    pub(super) fn work_window(&mut self, act: Act, given: Given<'_>, counted: &mut Counted) {
        // A code that is being entered goes first, and a window stays then. That it is so with the digits of
        // the softkeys too is assumed: the guide says it below those of the knob.
        if self.levels.open() == transponder::DIGITS && !self.has_window() {
            self.transponder.take_knob();
        }
        if self
            .transponder
            .work(act, given.now, &mut counted.transponder)
        {
            self.levels.touch(given.now);
            return;
        }
        if act == Act::DirectTo {
            self.turn_direct(given, counted);
            return;
        }
        if act == Act::Procedures {
            self.turn_procedures(counted);
            return;
        }
        if self.procedures.is_open() && act != Act::FlightPlan {
            self.procedures.work(act, &mut Around::of(given, counted));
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
        // What the other display has done before in this step is no news to what is begun only now.
        self.plan.keep_up(&counted.plan);
        match act {
            Act::LargeFms(clicks) => {
                self.plan.large(clicks, &Around::of(given, counted));
                self.references.go(clicks, counted);
                self.alerts.turn(clicks, counted.utility.messages());
            }
            Act::SmallFms(clicks) => {
                self.plan.small(clicks, &Around::of(given, counted));
                self.references.turn(clicks, counted);
                self.alerts.turn(clicks, counted.utility.messages());
            }
            Act::Enter => {
                self.references.enter(counted);
                let at = here(given.readings, given.now);
                self.plan.enter(&mut Around::of(given, counted), at);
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
                    self.transponder.release_knob();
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
        let (leg, waypoint) = self.plan.selected(counted.plan.navigation());
        let database = given.database;
        let near = waypoint.or_else(|| self.nearest.chosen(database));
        self.close_windows();
        if opens {
            self.transponder.release_knob();
            self.direct.open(leg, near, &counted.plan, database);
        }
    }

    /// Opens the window with the procedures in the place of the others, or closes it, which is assumed for this
    /// display.
    fn turn_procedures(&mut self, counted: &Counted) {
        let opens = !self.procedures.is_open() && !self.shown.is_unusual;
        self.close_windows();
        if opens {
            self.transponder.release_knob();
            self.procedures.open(&counted.plan);
        }
    }

    /// Whether one of them is open.
    const fn has_window(&self) -> bool {
        self.alerts.is_open()
            || self.references.is_open()
            || self.plan.has_cursor()
            || self.direct.is_open()
            || self.procedures.is_open()
            || self.nearest.is_open()
    }

    /// Closes whichever window of the lower right corner is open.
    pub(super) fn close_windows(&mut self) {
        self.alerts.close();
        self.references.close();
        self.plan.leave();
        self.direct.close();
        self.procedures.close();
        self.nearest.close();
    }

    /// The frequency that the crew has just taken over from a window, once.
    pub(crate) const fn take_frequency(&mut self) -> Option<u32> {
        self.taken.take()
    }
}
