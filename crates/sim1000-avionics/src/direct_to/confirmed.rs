// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What becomes of it when the crew confirms something in the window.

use avionics_base::navdata::PointKind;

use super::{Cursor, DirectOutcome, DirectTo, Origin, Over};
use crate::around::Around;
use crate::flight_plan::{Destination, How};
use crate::hold_window::HoldWork;
use crate::plan_work::PlanFault;
use crate::submenu::Taken;
use crate::waypoint::{Confirmed, Found, Index, Search, Waypoint};

impl DirectTo {
    /// Confirms. The first time it accepts the waypoint, or the course, and the second time that is flown.
    pub(super) fn enter(&mut self, around: &mut Around<'_>) -> DirectOutcome {
        if self.menu.is_some() {
            return if self.choose_option(around) {
                DirectOutcome::Stay
            } else {
                DirectOutcome::Close
            };
        }
        if let Some(lists) = self.lists.take() {
            match lists.confirm(around) {
                Taken::It(listed) => {
                    self.take(&listed.waypoint);
                    if let Some(leg) = listed.leg {
                        self.origin = Origin::Plan(Some(leg));
                    }
                }
                Taken::Nothing => {}
                Taken::Changed(now) => self.lists = Some(now),
            }
            return DirectOutcome::Stay;
        }
        match self.over.take() {
            Some(Over::Duplicates(all)) => {
                self.settle(around.index().confirm_of(&all));
                return DirectOutcome::Stay;
            }
            Some(Over::Fault(_)) => return DirectOutcome::Stay,
            None => {}
        }
        match self.cursor {
            Cursor::Waypoint => self.accept(around.index()),
            Cursor::Altitude | Cursor::Before => self.enter_crossing(around),
            Cursor::Course => {
                let is_course = self.course.is_none_or(|course| course.degrees().is_some());
                if is_course {
                    self.cursor = Cursor::Activate;
                }
            }
            Cursor::Activate => {
                return if self.activate(around) {
                    DirectOutcome::Stay
                } else {
                    DirectOutcome::Close
                };
            }
            Cursor::Hold => return self.open_hold(around),
        }
        DirectOutcome::Stay
    }

    /// Opens the `Hold at` window for the current `Direct To` waypoint (`FPL-155`, `FPL-161`).
    fn open_hold(&mut self, around: &Around<'_>) -> DirectOutcome {
        if self.found.is_some_and(|found| found.has_others) {
            self.accept(around.index());
            return DirectOutcome::Stay;
        }
        let Some(waypoint) = self.found.map(|found| found.waypoint) else {
            self.cursor = Cursor::Waypoint;
            return DirectOutcome::Stay;
        };
        let course = self
            .course
            .and_then(|c| c.degrees())
            .or_else(|| around.course_to(self.found.as_ref()));
        let leg = self.leg(around.plan);
        DirectOutcome::OpenHold(HoldWork::open_direct_to(leg, &waypoint, course))
    }

    /// Accepts the waypoint that is shown, or asks which one is meant. A name that nobody knows is not accepted,
    /// and no waypoint is made of it here. Basis of that: assumed; the guide has the making of one with the pages
    /// of the waypoints and the flight plan. A database that cannot be read may know it, and the crew is told so.
    fn accept(&mut self, index: Index<'_>) {
        if self.renew(index) {
            // The crew has not seen yet what it would accept.
            return;
        }
        if self.origin == Origin::Entered {
            let ident = self.search.ident.ident();
            self.settle(index.confirm(ident, self.found.as_ref()));
        } else if self.found.is_some() {
            self.cursor = Cursor::Activate;
        } else if self.search.may_be_there(index) {
            self.over = Some(Over::Fault(PlanFault::DatabaseUnreadable));
        }
    }

    /// What an identifier leads to that the crew has confirmed.
    fn settle(&mut self, answer: Confirmed) {
        match answer {
            Confirmed::It(waypoint) => self.take(&waypoint),
            Confirmed::Several(all) => self.over = Some(Over::Duplicates(all)),
            Confirmed::Another(found) => {
                self.found = Some(found);
                self.forget();
                self.cursor = Cursor::Waypoint;
            }
            Confirmed::Unreadable => self.over = Some(Over::Fault(PlanFault::DatabaseUnreadable)),
            Confirmed::Nobody => {}
        }
    }

    /// Looks again for what the letters have found, or not found, once the crew has deleted or made a waypoint
    /// on the other display. True: the window shows something else now.
    fn renew(&mut self, index: Index<'_>) -> bool {
        let is_stale = self.origin == Origin::Entered
            && match &self.found {
                Some(found) => index.is_gone(&found.waypoint),
                None => index.has_own(self.search.ident.ident()),
            };
        if is_stale {
            self.found = index.follow(&mut self.search.ident);
            self.forget();
        }
        is_stale
    }

    fn take(&mut self, waypoint: &Waypoint) {
        let is_it = |found: Found| {
            let shown = found.waypoint;
            (shown.ident, shown.at) == (waypoint.ident, waypoint.at)
        };
        if !self.found.is_some_and(is_it) {
            self.forget();
        }
        self.search = Search::whole(Some(waypoint.ident));
        self.found = Some(Found::alone(*waypoint));
        self.origin = Origin::Chosen;
        self.cursor = Cursor::Activate;
    }

    /// Flies there. False: the window has done its work.
    fn activate(&mut self, around: &mut Around<'_>) -> bool {
        if self.found.is_some_and(|found| found.has_others) {
            // The crew has gone past the name without saying which one is meant.
            self.accept(around.index());
            return true;
        }
        let found = self.found.map(|found| found.waypoint);
        // The other display may have deleted one of the crew. One of the plan stays there.
        let can_go = !matches!(self.origin, Origin::Plan(_) | Origin::Pointed);
        let is_there = |waypoint: &Waypoint| {
            let own = around.points.get(waypoint.ident).map(|point| point.at);
            !can_go || waypoint.kind != PointKind::User || own == Some(waypoint.at)
        };
        let Some(waypoint) = found.filter(is_there) else {
            self.found = None;
            self.cursor = Cursor::Waypoint;
            return true;
        };
        if around.here.at.is_none() {
            self.over = Some(Over::Fault(PlanFault::NoPosition));
            return true;
        }
        let to = Destination {
            leg: self.leg(around.plan),
            point: waypoint.point(),
        };
        let how = How {
            course: self.course.and_then(|course| course.degrees()),
            north: around.north,
            altitude: self.altitude_to_fly(around.plan),
            before_nm: self.before_to_fly(around.plan),
        };
        let is_flown = around.plan.fly_direct(to, how, around.here);
        if is_flown {
            if self.origin == Origin::Pointed {
                around.put_temporary(waypoint.ident, waypoint.at);
            }
            around.recent.remember(waypoint);
        } else {
            self.over = Some(Over::Fault(PlanFault::Invalid));
        }
        !is_flown
    }
}
