// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the keys and the knob do that work the windows of the lower right corner.

use avionics_base::readings::Readings;
use avionics_base::time::Time;
use avionics_plan::Here;

use super::{Act, FlightUnit};
use crate::engine_strip::Counted;
use crate::user_page::here;

impl FlightUnit {
    /// Works the window that is open at the lower right, of which there is one at a time or none: the others
    /// do nothing then.
    pub(super) fn work_window(
        &mut self,
        act: Act,
        now: Time,
        readings: &Readings<'_>,
        counted: &mut Counted,
    ) {
        // A code that is being entered goes first, and a window stays then. That it is so with the digits of
        // the softkeys too is assumed: the guide says it below those of the knob.
        if matches!(act, Act::PushFms | Act::Clear) && self.transponder.cancel() {
            return;
        }
        let utility = &mut counted.utility;
        match act {
            Act::LargeFms(clicks) => {
                self.plan.large(clicks, counted.plan.navigation());
                self.references.go(clicks, utility);
                self.alerts.turn(clicks, utility.messages());
            }
            Act::SmallFms(clicks) => {
                self.plan.small(clicks, counted.plan.navigation());
                self.references.turn(clicks, utility);
                self.alerts.turn(clicks, utility.messages());
            }
            Act::Enter => {
                self.references.enter(utility);
                let here = Here {
                    at: here(readings, now),
                };
                self.plan
                    .enter(&mut counted.points, &mut counted.plan, here);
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

    /// Closes whichever window of the lower right corner is open.
    pub(super) fn close_windows(&mut self) {
        self.alerts.close();
        self.references.close();
        self.plan.leave();
    }
}
