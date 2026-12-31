// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew does on one display with the active flight plan: the cursor in its list, the entry of a
//! waypoint by its name, and what is asked and said there.
//!
//! Not here yet: the airports where the plan begins and ends, and most of what the menu offers.

use avionics_base::memory::Ident;
use avionics_base::navdata::ProcedureKind;
use avionics_plan::LegId;

use crate::around::Around;
use crate::flight_plan::{FlightPlan, Navigation};
use crate::menu::{Menu, MenusError};
use crate::pages::Group;
use crate::plan_comment::CommentEntry;
use crate::plan_list::spots;
use crate::submenu;
use crate::user_page::Entry;
use crate::waypoint::{Duplicates, Found, Index, Search, Waypoint};

/// Where the cursor can stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Spot {
    /// On the name of the plan above the list, where the crew can write a comment.
    Comment,
    /// On the line above the points of the procedure of this kind.
    Procedure(ProcedureKind),
    /// On the point to which this leg leads.
    Leg(LegId),
    /// On the altitude beside that point.
    Altitude(LegId),
    /// On the line below the points of the crew, in which another one can be entered.
    Room,
}

/// The page with the active flight plan, the first of its group.
pub(crate) const ACTIVE_PLAN: &str = "Active Flight Plan";

/// What is going on over the list.
#[expect(
    clippy::large_enum_variant,
    reason = "nothing here allocates, and there is one step at a time"
)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum Step {
    #[default]
    Nothing,
    Entry(Search, Option<Found>),
    Lists(submenu::Lists),
    Comment(CommentEntry),
    Duplicates(Duplicates),
    Make(Ident, bool),
    Remove(LegId, PlanQuestion, bool),
    Altitude(LegId, AltitudeStep),
    Along(AlongEntry),
    Down(LegId, PlanQuestion, bool),
    Chosen(PlanOption, bool),
    Fault(PlanFault),
    Modified,
}

impl Step {
    /// An entry without a letter.
    fn blank() -> Self {
        Self::Entry(Search::of(Entry::of(None)), None)
    }
}

/// What a display remembers of it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct PlanWork {
    has_cursor: bool,
    /// Where the crew has put the cursor. None before that, and where the plan has lost that leg.
    spot: Option<Spot>,
    /// The line on which the entry was opened, which counts while there is one.
    opened_at: Option<Spot>,
    step: Step,
    /// The menu of the window of the flight display. The other display has one for all its pages.
    menu: Option<Menu>,
    /// How often the plan was changed as far as this display knows.
    known: u32,
    /// The crew has just confirmed that the plan is to be stored.
    stores: bool,
    /// The crew has just confirmed to go down to the end of this leg.
    goes_down: Option<LegId>,
}

impl PlanWork {
    /// The cursor comes: on the active leg, and without one on the first line where it can stand. Basis:
    /// assumed.
    pub(crate) fn open(&mut self) {
        self.leave();
        self.has_cursor = true;
    }

    /// Pushes the knob: the cursor comes, or goes with whatever was not confirmed. What the menu asks without a
    /// cursor goes too, and none comes, which is assumed.
    pub(crate) fn push(&mut self) {
        if self.is_working() {
            self.leave();
        } else {
            self.open();
        }
    }

    /// The cursor goes with whatever was not confirmed.
    pub(crate) fn leave(&mut self) {
        *self = Self {
            known: self.known,
            ..Self::default()
        };
    }

    /// Opens an empty entry, where the cursor stands or else on the first line, as the softkey for a new waypoint
    /// does.
    pub(crate) fn begin(&mut self) {
        if !self.has_cursor || self.spot == Some(Spot::Comment) {
            self.open();
        }
        self.opened_at = None;
        self.spot = self.spot.map(Spot::at_name);
        self.step = Step::blank();
    }

    /// The cursor comes on the name of the plan.
    pub(crate) fn open_at_comment(&mut self) {
        self.open();
        self.spot = Some(Spot::Comment);
    }

    /// Whether the cursor stands on the name of the plan, and nothing is entered or asked there.
    pub(crate) fn is_at_comment(&self) -> bool {
        self.has_cursor && self.step == Step::Nothing && self.spot == Some(Spot::Comment)
    }

    /// What is being written about the plan.
    pub(crate) const fn comment(&self) -> Option<CommentEntry> {
        match self.step {
            Step::Comment(entry) => Some(entry),
            _ => None,
        }
    }

    /// Says that a stored plan has no place.
    pub(crate) const fn refuse(&mut self, fault: PlanFault) {
        self.step = Step::Fault(fault);
    }

    /// The cursor comes for a procedure of this `kind` that this display has just loaded, of which the crew need not
    /// be told: on the line above its points, as in 02177-03b#fig-5-71 and #fig-5-75, or on the active leg where that
    /// is one of them, as in #fig-5-69.
    pub(crate) fn open_loaded(&mut self, kind: ProcedureKind, navigation: &Navigation) {
        self.open();
        self.known = self.known.wrapping_add(1);
        let its = navigation.plan().places(kind.into());
        let is_flown = navigation
            .active_place()
            .is_some_and(|place| its.contains(&place));
        self.spot = (!is_flown).then_some(Spot::Procedure(kind));
    }

    /// Looks whether the other display has changed the plan. True: the crew was at work here, and is told so
    /// now. What was not confirmed is lost then, which is assumed.
    pub(crate) fn notice(&mut self, plan: &FlightPlan) -> bool {
        let is_told = self.known != plan.changes() && self.is_working();
        self.known = plan.changes();
        if is_told {
            self.step = Step::Modified;
        }
        is_told
    }

    /// Whether nobody has changed the plan since this display last looked.
    pub(crate) const fn has_seen(&self, plan: &FlightPlan) -> bool {
        self.known == plan.changes()
    }

    /// Takes the plan as it is, as this display has changed it itself.
    pub(crate) const fn see(&mut self, plan: &FlightPlan) {
        self.known = plan.changes();
    }

    /// Takes the plan as it is while nothing is entered or asked. The window of the flight display has its cursor for
    /// as long as it is open, so that this alone says nothing of whether the crew is at work there. Basis: assumed.
    pub(crate) fn keep_up(&mut self, plan: &FlightPlan) {
        if self.step == Step::Nothing {
            self.known = plan.changes();
        }
    }

    /// Looks again for what an entry has found, or not found, once the crew has deleted or made a waypoint on the
    /// other display. True: the window shows something else now.
    pub(crate) fn renew(&mut self, index: Index<'_>) -> bool {
        let Step::Entry(search, found) = &mut self.step else {
            return false;
        };
        // A waypoint of the crew is found by its identifier alone.
        let is_stale = search.is_by_ident()
            && match found {
                Some(found) => index.is_gone(&found.waypoint),
                None => index.has_own(search.ident.ident()),
            };
        if is_stale {
            *found = index.follow(&mut search.ident);
        }
        is_stale
    }

    /// Whether a waypoint is being entered, from the first letter until it is in the plan.
    const fn is_entering(&self) -> bool {
        matches!(
            self.step,
            Step::Entry(..) | Step::Lists(_) | Step::Duplicates(_) | Step::Make(..)
        )
    }

    /// Whether the knobs belong to the list.
    pub(crate) const fn has_cursor(&self) -> bool {
        self.has_cursor
    }

    /// Whether the knobs and keys belong to it: there is a cursor, or something is asked or said without one.
    pub(crate) fn is_working(&self) -> bool {
        self.has_cursor || self.step != Step::Nothing
    }

    /// Opens the menu of the window. One that is open stays as it is, and what was entered and not confirmed
    /// is lost. Basis of both: assumed, as with the references. That it offers what that of the page does is
    /// assumed too.
    pub(crate) fn open_menu(
        &mut self,
        plan: &FlightPlan,
        can_store: bool,
        has_position: bool,
    ) -> Result<(), MenusError> {
        if self.has_cursor && self.menu.is_none() {
            self.drop_unconfirmed();
            let navigation = plan.navigation();
            let spot = self.spot(navigation);
            let leg = self.leg(navigation);
            let is_available = |label: &str| {
                let option = PlanOption::of(label, navigation, spot);
                option.is_some_and(|option| option.is_available(navigation, can_store))
                    || self.offers_along(label, navigation)
                    || crate::hold_window::offers_menu_hold(label, plan, leg, has_position)
            };
            let menu = Menu::of(Group::FlightPlan.name(), ACTIVE_PLAN, is_available)?;
            self.menu = Some(menu);
        }
        Ok(())
    }

    /// What was entered or asked and is not confirmed is lost, because a menu opens. Basis: assumed.
    pub(crate) fn drop_unconfirmed(&mut self) {
        self.step = Step::Nothing;
    }

    /// Closes the menu and leaves the window.
    pub(crate) const fn close_menu(&mut self) {
        self.menu = None;
    }

    /// The menu of the window, if it is open.
    pub(crate) const fn menu(&self) -> Option<Menu> {
        self.menu
    }

    /// Asks whether to do what the menu offers.
    pub(crate) const fn ask(&mut self, option: PlanOption) {
        self.step = Step::Chosen(option, true);
    }

    /// Where the cursor stands now.
    pub(crate) fn spot(&self, navigation: &Navigation) -> Option<Spot> {
        if !self.has_cursor {
            return None;
        }
        let is_there = |spot: &Spot| match *spot {
            Spot::Altitude(id) => has_altitude(navigation, id),
            spot => stops(navigation, Stops::Names).any(|one| one == spot),
        };
        let active = navigation.active_place();
        let active = active.and_then(|place| navigation.plan().legs().get(place));
        let opened_at = self.opened_at.filter(|_| self.is_entering());
        opened_at
            .or(self.spot)
            .filter(is_there)
            .or_else(|| active.map(|leg| Spot::Leg(leg.id())))
            .or_else(|| spots(navigation).next())
    }

    /// The leg at whose end the cursor stands.
    pub(crate) fn leg(&self, navigation: &Navigation) -> Option<LegId> {
        match self.spot(navigation)? {
            Spot::Leg(id) | Spot::Altitude(id) => Some(id),
            Spot::Procedure(_) | Spot::Room | Spot::Comment => None,
        }
    }

    /// The leg of the active plan that is highlighted in the list of that.
    pub(crate) fn listed_leg(&self) -> Option<LegId> {
        match &self.step {
            Step::Lists(lists) => lists.chosen_leg(),
            _ => None,
        }
    }

    /// What is selected for the key of the direct course: the waypoint in the window over the list, or without one
    /// the leg at the cursor.
    pub(crate) fn selected(&self, navigation: &Navigation) -> (Option<LegId>, Option<Waypoint>) {
        if let Some(listed) = self.listed_leg() {
            return (Some(listed), None);
        }
        let waypoint = match &self.step {
            Step::Entry(_, found) => found.map(|found| found.waypoint),
            Step::Lists(lists) => lists.chosen().copied(),
            Step::Duplicates(all) => all.chosen().copied(),
            _ => None,
        };
        let leg = self.leg(navigation).filter(|_| waypoint.is_none());
        (leg, waypoint)
    }

    /// Turns the large ring: to another letter of an entry, and otherwise to another line. It stops at the name
    /// of the plan and at the last. Basis of that: assumed, as with the pages.
    pub(crate) fn large(&mut self, clicks: i8, around: &Around<'_>, of: Stops) {
        let navigation = around.plan.navigation();
        if self.has_lost_altitude(navigation) || self.choose(clicks, around.index()) {
            return;
        }
        match &mut self.step {
            Step::Lists(lists) => lists.large(clicks, around),
            Step::Entry(search, found) => search.go(clicks, found.as_ref()),
            Step::Comment(entry) => entry.go(clicks),
            Step::Altitude(_, AltitudeStep::Entry(entry)) => entry.go(clicks),
            Step::Along(entry) => entry.nm.go(clicks),
            Step::Nothing => {
                let now = self.spot(navigation);
                let stops = || stops(navigation, of);
                let place = stops().position(|spot| Some(spot) == now);
                let last = stops().count().saturating_sub(1);
                let to = place.map(|place| place.saturating_add_signed(isize::from(clicks)));
                self.spot = to.and_then(|to| stops().nth(to.min(last)));
            }
            _ => {}
        }
    }

    /// Turns the small ring: it chooses the letter at the cursor of an entry. In the list the first click to the
    /// right opens an empty entry and does nothing else. Basis of that: assumed, as with the window of the page
    /// groups. To the left it opens the lists of waypoints, there and on an empty entry.
    ///
    /// On the name of the plan the first click opens the comment in the same way.
    ///
    /// The entry belongs to the line on which it was opened, whichever leg becomes active meanwhile. With every
    /// letter it shows the first waypoint in the `index` that begins so.
    pub(crate) fn small(&mut self, clicks: i8, around: &Around<'_>) {
        let index = around.index();
        let navigation = around.plan.navigation();
        if clicks == 0
            || self.has_lost_altitude(navigation)
            || self.choose(clicks, index)
            || !self.has_cursor
        {
            return;
        }
        let spot = self.spot(navigation);
        match &mut self.step {
            Step::Lists(lists) => lists.small(clicks, around),
            Step::Entry(search, _) if clicks < 0 && search.is_blank() => {
                self.step = Step::Lists(submenu::Lists::open(around));
            }
            Step::Entry(search, found) => *found = search.turn(clicks, index),
            Step::Comment(entry) => entry.turn(clicks),
            Step::Altitude(_, AltitudeStep::Entry(entry)) => entry.turn(clicks),
            Step::Along(entry) => entry.nm.turn(clicks),
            Step::Nothing if let Some(Spot::Altitude(id)) = spot => {
                self.open_altitude(id, clicks, navigation);
            }
            Step::Nothing if self.spot == Some(Spot::Comment) => {
                let mut entry = CommentEntry::of(around.plan.comment());
                entry.turn(clicks.saturating_sub(clicks.signum()));
                self.step = Step::Comment(entry);
            }
            Step::Nothing if clicks < 0 => {
                self.opened_at = spot;
                self.step = Step::Lists(submenu::Lists::open(around));
            }
            Step::Nothing => {
                let mut search = Search::of(Entry::of(None));
                self.opened_at = spot;
                let found = search.turn(clicks.saturating_sub(1), index);
                self.step = Step::Entry(search, found);
            }
            _ => {}
        }
    }

    /// Highlights another option of the menu, another waypoint of one name, or the other answer. False: there
    /// is none of them.
    fn choose(&mut self, clicks: i8, index: Index<'_>) -> bool {
        if let Some(menu) = &mut self.menu {
            menu.turn(clicks);
            return true;
        }
        let is_yes = match &mut self.step {
            Step::Make(_, is_yes)
            | Step::Remove(_, _, is_yes)
            | Step::Chosen(_, is_yes)
            | Step::Down(_, _, is_yes)
            | Step::Altitude(_, AltitudeStep::Remove { is_yes, .. }) => is_yes,
            Step::Duplicates(all) => {
                // The last one may have been deleted on the other display. Then the old list stays until it is
                // confirmed, where it is looked for again.
                *all = index.turned(all, clicks).unwrap_or(*all);
                return true;
            }
            Step::Nothing
            | Step::Entry(..)
            | Step::Comment(_)
            | Step::Altitude(_, AltitudeStep::Entry(_))
            | Step::Along(_)
            | Step::Lists(_)
            | Step::Fault(_)
            | Step::Modified => return false,
        };
        match clicks {
            0 => {}
            1.. => *is_yes = false,
            _ => *is_yes = true,
        }
        true
    }

    /// Takes back: a menu or a window closes, and the lists of waypoints leave an empty entry. Otherwise it asks
    /// whether to take out the point or the procedure at the cursor. False: there is nothing for it to do.
    pub(crate) fn clear(&mut self, navigation: &Navigation) -> bool {
        if self.menu.take().is_some() || self.has_lost_altitude(navigation) {
            return true;
        }
        match core::mem::take(&mut self.step) {
            Step::Nothing => {}
            Step::Lists(_) => {
                self.step = Step::blank();
                return true;
            }
            _ => return true,
        }
        let id = match self.spot(navigation) {
            Some(Spot::Leg(id)) => id,
            Some(Spot::Altitude(id)) => return self.ask_altitude(id, navigation),
            Some(Spot::Procedure(kind)) => {
                let its = navigation.plan().procedure(kind);
                if let Some(procedure) = its {
                    self.ask(PlanOption::Remove(*procedure));
                }
                return its.is_some();
            }
            Some(Spot::Room | Spot::Comment) | None => return false,
        };
        let mut legs = navigation.plan().legs().iter();
        let leg = legs.find(|leg| leg.id() == id);
        let Some((leg, point)) = leg.and_then(|leg| Some((leg, leg.ends_at()?))) else {
            return false;
        };
        let question = if is_along(leg) {
            PlanQuestion::RemoveAlong
        } else {
            PlanQuestion::Remove(point.ident)
        };
        self.step = Step::Remove(id, question, true);
        true
    }
}

mod along;
mod altitude;
mod confirmed;
mod down;
mod option;
#[cfg(test)]
mod tests;
mod window;

use along::{AlongEntry, is_along};
pub(crate) use altitude::Stops;
use altitude::{AltitudeStep, has_altitude, stops};
pub(crate) use option::ACTIVATE;
pub use option::PlanOption;
pub use window::{PlanFault, PlanQuestion, PlanWindow};
