// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the keys and the knob do that work the windows of the lower right corner.

use super::{Act, FlightUnit};
use crate::around::Around;
use crate::bearings::dme;
use crate::deck::Given;
use crate::engine_strip::Counted;
use crate::navigation_source::Source;
use crate::plan_work::Stops;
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
        if self.key.is_open() && act != Act::FlightPlan {
            // That the plan comes after loading is assumed: 02177-03b#fig-5-69 has it on the other display.
            if let Some(kind) = self.key.work(act, &mut Around::of(given, counted)) {
                self.plan.open_loaded(kind, counted.plan.navigation());
            }
            return;
        }
        if self.nearest.is_open() && act != Act::FlightPlan {
            self.taken = self.nearest.work(act, given.database);
            return;
        }
        if self.work_aux_window(act, given, counted) {
            return;
        }
        // What the other display has done before in this step is no news to what is begun only now.
        self.plan.keep_up(&counted.plan);
        match act {
            Act::LargeFms(clicks) => {
                self.plan
                    .large(clicks, &Around::of(given, counted), Stops::Names);
                self.references.go(clicks, counted);
                self.alerts.turn(clicks, counted.utility.messages());
            }
            Act::SmallFms(clicks) => {
                self.plan.small(clicks, &Around::of(given, counted));
                self.references.turn(clicks, counted);
                self.alerts.turn(clicks, counted.utility.messages());
            }
            Act::Enter => self.enter_plan_or_hold(given, counted),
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

    /// Handles `ENT` for the flight plan window, opening `Hold at` when a hold menu item is chosen.
    fn enter_plan_or_hold(&mut self, given: Given<'_>, counted: &mut Counted) {
        self.references.enter(counted);
        let at = here(given.readings, given.now);
        let chosen = self.plan.menu().and_then(|menu| menu.chosen());
        let leg = self.plan.leg(counted.plan.navigation());
        let mut around = Around::of(given, counted);
        if let Some(hold) =
            chosen.and_then(|label| crate::hold_window::begin_menu_hold(label, leg, &around, at))
        {
            self.plan.close_menu();
            self.key.open_hold(hold);
        } else {
            self.plan.enter(&mut around, at);
        }
    }

    /// Handles the backlight menu and the DME tuning window, if either is open.
    fn work_aux_window(&mut self, act: Act, given: Given<'_>, counted: &mut Counted) -> bool {
        if act == Act::FlightPlan {
            return false;
        }
        if self.backlight.is_open() {
            self.backlight.work(act, &mut counted.setup.backlights);
            return true;
        }
        if self.dme.is_open() {
            let nav = dme::nav_frequencies(given.readings, given.now);
            let has_dme = counted.instruments.dme.is_installed();
            let adf = &mut counted.instruments.adf;
            self.dme
                .work(act, (&mut counted.setup.dme, nav), (adf, has_dme));
            return true;
        }
        false
    }

    /// Opens the window for a direct course in the place of the others, or closes it. Basis of that: assumed,
    /// as with the flight plan.
    fn turn_direct(&mut self, given: Given<'_>, counted: &Counted) {
        let opens = !self.key.is_direct() && !self.shown.is_unusual;
        let (leg, waypoint) = self.plan.selected(counted.plan.navigation());
        let database = given.database;
        let near = waypoint.or_else(|| self.nearest.chosen(database));
        let map = self.shown.over_ground.map;
        let map = map.filter(|_| counted.maps.flight.has_pointer());
        let pointed = map.and_then(|map| map.pointer);
        self.close_windows();
        if opens {
            self.transponder.release_knob();
            if let Some(pointed) = &pointed {
                let index = given.index(&counted.points, &counted.plan);
                self.key.open_pointed(pointed, &counted.plan, index);
            } else {
                self.key.open_direct(leg, near, &counted.plan, database);
            }
        }
    }

    /// Opens the window with the procedures in the place of the others, or closes it, which is assumed for this
    /// display.
    fn turn_procedures(&mut self, counted: &Counted) {
        let opens = !self.key.has_procedures() && !self.shown.is_unusual;
        self.close_windows();
        if opens {
            self.transponder.release_knob();
            self.key.open_procedures(
                &counted.plan,
                counted.instruments.source() == Source::Satellites,
            );
        }
    }

    /// Whether one of them is open.
    pub(super) const fn has_window(&self) -> bool {
        self.alerts.is_open()
            || self.references.is_open()
            || self.plan.has_cursor()
            || self.key.is_open()
            || self.nearest.is_open()
            || self.backlight.is_open()
            || self.dme.is_open()
    }

    /// Closes whichever window of the lower right corner is open.
    pub(super) fn close_windows(&mut self) {
        self.alerts.close();
        self.references.close();
        self.plan.leave();
        self.key.close();
        self.nearest.close();
        self.backlight.close();
        self.dme.close();
    }

    /// The frequency that the crew has just taken over from a window, once.
    pub(crate) const fn take_frequency(&mut self) -> Option<u32> {
        self.taken.take()
    }
}
