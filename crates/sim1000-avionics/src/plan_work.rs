// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew does on one display with the active flight plan: the cursor in its list, the entry of a
//! waypoint by its name, and what is asked and said there.
//!
//! Not here yet: the lists of waypoints that the knob opens the other way round, the waypoints of a
//! database and with them the airports where the plan begins and ends, the menu, and what one display says when
//! the other has changed the plan.

use avionics_base::command::carry_out;
use avionics_base::memory::Ident;
use avionics_base::navdata::{NavPoint, PointKind};
use avionics_plan::{Here, LegId, PlanCommand, PlanRefusal};

use crate::flight_plan::{FlightPlan, Navigation};
use crate::plan_list::spots;
use crate::user_page::Entry;
use crate::user_points::{UserPoint, UserPoints};

/// Where the cursor can stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Spot {
    /// On the point to which this leg leads.
    Leg(LegId),
    /// On the line below the points of the crew, in which another one can be entered.
    Room,
}

/// What is asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanQuestion {
    /// Whether to make a waypoint of this name, which nobody knows, where the aircraft is.
    Make(Ident),
    /// Whether to take the point of this name out of the plan.
    Remove(Ident),
}

/// Why the plan stays as it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanFault {
    /// It has as many points as it can have.
    Full,
    /// The plan does not allow it. The guide says so of a point that cannot be taken out; that it goes
    /// for one that cannot be put in too is assumed.
    Invalid,
}

/// The window over the list.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PlanWindow {
    /// A name is being entered.
    Entry {
        /// The letters.
        entry: Entry,
        /// The cursor is in the dark half of its flashing.
        is_dark: bool,
        /// The waypoint of this name.
        point: Option<UserPoint>,
    },
    /// Something is asked.
    Question {
        /// What it is.
        what: PlanQuestion,
        /// Whether the answer that does it is highlighted.
        is_yes: bool,
    },
    /// The plan was not changed. The key that confirms closes it. Basis: assumed, as is that the key that
    /// takes back does too.
    Fault(PlanFault),
}

/// What is going on over the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Step {
    #[default]
    Nothing,
    Entry(Entry),
    Make(Ident, bool),
    Remove(LegId, Ident, bool),
    Fault(PlanFault),
}

/// What a display remembers of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct PlanWork {
    has_cursor: bool,
    /// Where the crew has put the cursor. None before that, and where the plan has lost that leg.
    spot: Option<Spot>,
    step: Step,
}

impl PlanWork {
    /// The cursor comes: on the active leg, and without one on the first line where it can stand. Basis:
    /// assumed.
    pub(crate) fn open(&mut self) {
        *self = Self {
            has_cursor: true,
            ..Self::default()
        };
    }

    /// Pushes the knob: the cursor comes, or goes with whatever was not confirmed.
    pub(crate) fn push(&mut self) {
        if self.has_cursor {
            self.leave();
        } else {
            self.open();
        }
    }

    /// The cursor goes with whatever was not confirmed.
    pub(crate) fn leave(&mut self) {
        *self = Self::default();
    }

    /// Whether the knobs belong to the list.
    pub(crate) const fn has_cursor(&self) -> bool {
        self.has_cursor
    }

    /// Where the cursor stands now.
    pub(crate) fn spot(&self, navigation: &Navigation) -> Option<Spot> {
        if !self.has_cursor {
            return None;
        }
        let is_there = |spot: &Spot| spots(navigation).any(|one| one == *spot);
        let active = navigation.active_place();
        let active = active.and_then(|place| navigation.plan().legs().get(place));
        self.spot
            .filter(is_there)
            .or_else(|| active.map(|leg| Spot::Leg(leg.id())))
            .or_else(|| spots(navigation).next())
    }

    /// Turns the large ring: to another letter of an entry, and otherwise to another line. It stops at the
    /// first and at the last. Basis of that: assumed, as with the pages.
    pub(crate) fn large(&mut self, clicks: i8, navigation: &Navigation) {
        if self.answer(clicks) {
            return;
        }
        match &mut self.step {
            Step::Entry(entry) => entry.go(clicks),
            Step::Nothing => {
                let now = self.spot(navigation);
                let place = spots(navigation).position(|spot| Some(spot) == now);
                let last = spots(navigation).count().saturating_sub(1);
                let to = place.map(|place| place.saturating_add_signed(isize::from(clicks)));
                self.spot = to.and_then(|to| spots(navigation).nth(to.min(last)));
            }
            _ => {}
        }
    }

    /// Turns the small ring: it chooses the letter at the cursor of an entry. In the list the first click
    /// opens an empty entry and does nothing else. Basis of that: assumed, as with the window of the page groups.
    pub(crate) fn small(&mut self, clicks: i8) {
        if clicks == 0 || self.answer(clicks) || !self.has_cursor {
            return;
        }
        match &mut self.step {
            Step::Entry(entry) => entry.turn(clicks),
            Step::Nothing => {
                let mut entry = Entry::of(None);
                entry.turn(clicks.saturating_sub(clicks.signum()));
                self.step = Step::Entry(entry);
            }
            _ => {}
        }
    }

    /// Highlights the other answer. False: nothing is asked.
    fn answer(&mut self, clicks: i8) -> bool {
        let (Step::Make(_, is_yes) | Step::Remove(_, _, is_yes)) = &mut self.step else {
            return false;
        };
        match clicks {
            0 => {}
            1.. => *is_yes = false,
            _ => *is_yes = true,
        }
        true
    }

    /// Confirms what is entered or highlighted, with the aircraft `here`. A waypoint of the crew that is not
    /// there is made first, where the aircraft is; while that is not known none is made, which is assumed.
    pub(crate) fn enter(&mut self, points: &mut UserPoints, plan: &mut FlightPlan, here: Here) {
        match core::mem::take(&mut self.step) {
            Step::Entry(entry) => {
                let ident = entry.ident();
                if points.get(ident).is_some() {
                    self.insert(ident, points, plan, here);
                } else if !ident.is_empty() {
                    self.step = Step::Make(ident, true);
                }
            }
            Step::Make(ident, true) => {
                if here.at.is_some_and(|here| points.make(ident, here)) {
                    self.insert(ident, points, plan, here);
                }
            }
            Step::Remove(id, _, true) => self.remove(id, plan, here),
            Step::Make(..) | Step::Remove(..) | Step::Fault(_) | Step::Nothing => {}
        }
    }

    /// Puts the waypoint of this name before the point at the cursor, which stays there.
    fn insert(&mut self, ident: Ident, points: &UserPoints, plan: &mut FlightPlan, here: Here) {
        let Some(point) = points.get(ident) else {
            return;
        };
        // It stays also where the crew has not turned it yet, or it would be on the new point in an empty plan.
        self.spot = self.spot(plan.navigation());
        let before = match self.spot {
            Some(Spot::Leg(id)) => Some(id),
            Some(Spot::Room) | None => None,
        };
        let point = NavPoint::new(ident, PointKind::User, point.at);
        self.carry_out(&PlanCommand::Insert { point, before }, plan, here);
    }

    /// Takes a leg out. The cursor goes to the line below, where the next one stands then.
    fn remove(&mut self, id: LegId, plan: &mut FlightPlan, here: Here) {
        let navigation = plan.navigation();
        let below = spots(navigation).skip_while(|spot| *spot != Spot::Leg(id));
        let next = below.take(2).last();
        self.carry_out(&PlanCommand::Remove(id), plan, here);
        if self.step == Step::Nothing {
            self.spot = next;
        }
    }

    fn carry_out(&mut self, command: &PlanCommand, plan: &mut FlightPlan, here: Here) {
        if let Err(refusal) = carry_out(plan.navigation_mut(), command, &here) {
            self.step = Step::Fault(match refusal {
                PlanRefusal::Full => PlanFault::Full,
                _ => PlanFault::Invalid,
            });
        }
    }

    /// Takes back: a window closes. Otherwise it asks whether to take out the point at the cursor. False: there
    /// is nothing for it to do.
    pub(crate) fn clear(&mut self, navigation: &Navigation) -> bool {
        if core::mem::take(&mut self.step) != Step::Nothing {
            return true;
        }
        let Some(Spot::Leg(id)) = self.spot(navigation) else {
            return false;
        };
        let mut legs = navigation.plan().legs().iter();
        let leg = legs.find(|leg| leg.id() == id);
        let Some(point) = leg.and_then(|leg| leg.ends_at()) else {
            return false;
        };
        self.step = Step::Remove(id, point.ident, true);
        true
    }

    /// The window over the list, if there is one.
    pub(crate) fn window(&self, points: &UserPoints, is_dark: bool) -> Option<PlanWindow> {
        let (what, is_yes) = match self.step {
            Step::Nothing => return None,
            Step::Entry(entry) => {
                let point = points.get(entry.ident()).copied();
                return Some(PlanWindow::Entry {
                    entry,
                    is_dark,
                    point,
                });
            }
            Step::Fault(fault) => return Some(PlanWindow::Fault(fault)),
            Step::Make(ident, is_yes) => (PlanQuestion::Make(ident), is_yes),
            Step::Remove(_, ident, is_yes) => (PlanQuestion::Remove(ident), is_yes),
        };
        Some(PlanWindow::Question { what, is_yes })
    }
}

#[cfg(test)]
mod tests;
