// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew does on one display with the active flight plan: the cursor in its list, the entry of a
//! waypoint by its name, and what is asked and said there.
//!
//! Not here yet: the lists of waypoints that the knob opens the other way round, the waypoints of a
//! database and with them the airports where the plan begins and ends, and most of what the menu offers.

use avionics_base::command::Decide;
use avionics_base::memory::Ident;
use avionics_base::navdata::{NavPoint, PointKind};
use avionics_base::readings::Degrees;
use avionics_plan::{Here, LegId, PlanCommand, PlanRefusal, Progress};

use crate::flight_plan::{FlightPlan, Navigation};
use crate::menu::{Menu, MenusError};
use crate::navigation_status::Ahead;
use crate::pages::Group;
use crate::plan_list::spots;
use crate::user_page::Entry;
use crate::user_points::{MakeError, UserPoint, UserPoints};

/// Where the cursor can stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Spot {
    /// On the point to which this leg leads.
    Leg(LegId),
    /// On the line below the points of the crew, in which another one can be entered.
    Room,
}

/// The page with the active flight plan, the first of its group.
pub(crate) const ACTIVE_PLAN: &str = "Active Flight Plan";

/// What the menu does with the plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanOption {
    /// This leg is flown from now on.
    Activate(LegId),
    /// It is flown the other way.
    Invert,
    /// Everything goes out of it, and no leg is flown any more.
    Delete,
}

impl PlanOption {
    /// What the option with this label does while the cursor is at `spot`. None: nothing there, or nothing yet.
    pub(crate) fn of(label: &str, spot: Option<Spot>) -> Option<Self> {
        match label {
            "Activate Leg" => match spot? {
                Spot::Leg(id) => Some(Self::Activate(id)),
                Spot::Room => None,
            },
            "Invert Flight Plan" => Some(Self::Invert),
            "Delete Flight Plan" => Some(Self::Delete),
            _ => None,
        }
    }

    const fn command(self) -> PlanCommand {
        match self {
            Self::Activate(id) => PlanCommand::Activate(id),
            Self::Invert => PlanCommand::Invert,
            Self::Delete => PlanCommand::Clear,
        }
    }

    /// Whether the plan allows it now.
    pub(crate) fn is_available(self, navigation: &Navigation) -> bool {
        let (command, here) = (self.command(), Here::default());
        let can_come = match self {
            Self::Activate(id) => can_come(navigation, id),
            Self::Invert | Self::Delete => true,
        };
        can_come && navigation.decide(&command, &here).is_ok()
    }
}

/// Whether this leg can be the next one to be flown: it lies behind the active one, or nothing of the plan is
/// flown. That the active leg can be activated too while its point is flown direct to is assumed.
fn can_come(navigation: &Navigation, id: LegId) -> bool {
    let mut legs = navigation.plan().legs().iter();
    let place = legs.position(|leg| leg.id() == id);
    match place.and_then(|place| navigation.progress(place)) {
        None | Some(Progress::Next | Progress::Ahead) => true,
        Some(Progress::Active) => {
            let active = navigation.active();
            active.is_some_and(|active| active.direct().is_some())
        }
        Some(Progress::Behind) => false,
    }
}

/// What is asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanQuestion {
    /// Whether to make a waypoint of this name, which nobody knows, where the aircraft is.
    Make(Ident),
    /// Whether to take the point of this name out of the plan.
    Remove(Ident),
    /// Whether to do this, which the menu offers.
    Chosen(PlanOption),
}

/// Why the plan stays as it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanFault {
    /// It has as many points as it can have.
    Full,
    /// All 1,000 user waypoint places are already taken.
    UserPointsFull,
    /// A user waypoint with that identifier already exists.
    UserPointExists,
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
        /// The way straight to it.
        way: Ahead,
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
    /// The other display has changed the plan meanwhile. It closes as a fault does.
    Modified,
}

/// What is going on over the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Step {
    #[default]
    Nothing,
    Entry(Entry),
    Make(Ident, bool),
    Remove(LegId, Ident, bool),
    Chosen(PlanOption, bool),
    Fault(PlanFault),
    Modified,
}

/// What a display remembers of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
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

    /// An entry goes with the line on which it was opened, once the other display has taken that out: its
    /// waypoint has no place in the list any more. Basis: assumed.
    pub(crate) fn lose_entry(&mut self, navigation: &Navigation) {
        let is_entering = matches!(self.step, Step::Entry(_) | Step::Make(..));
        let is_there = |line: Spot| spots(navigation).any(|spot| spot == line);
        if is_entering && self.opened_at.is_some_and(|line| !is_there(line)) {
            self.step = Step::Nothing;
        }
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
    pub(crate) fn open_menu(&mut self, navigation: &Navigation) -> Result<(), MenusError> {
        if self.has_cursor && self.menu.is_none() {
            self.drop_unconfirmed();
            let spot = self.spot(navigation);
            let is_available = |label: &str| {
                PlanOption::of(label, spot).is_some_and(|option| option.is_available(navigation))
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
        let is_there = |spot: &Spot| spots(navigation).any(|one| one == *spot);
        let active = navigation.active_place();
        let active = active.and_then(|place| navigation.plan().legs().get(place));
        let is_entering = matches!(self.step, Step::Entry(_) | Step::Make(..));
        let opened_at = self.opened_at.filter(|_| is_entering);
        opened_at
            .or(self.spot)
            .filter(is_there)
            .or_else(|| active.map(|leg| Spot::Leg(leg.id())))
            .or_else(|| spots(navigation).next())
    }

    /// Turns the large ring: to another letter of an entry, and otherwise to another line. It stops at the
    /// first and at the last. Basis of that: assumed, as with the pages.
    pub(crate) fn large(&mut self, clicks: i8, navigation: &Navigation) {
        if self.choose(clicks) {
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
    ///
    /// The entry belongs to the line on which it was opened, whichever leg becomes active meanwhile.
    pub(crate) fn small(&mut self, clicks: i8, navigation: &Navigation) {
        if clicks == 0 || self.choose(clicks) || !self.has_cursor {
            return;
        }
        match &mut self.step {
            Step::Entry(entry) => entry.turn(clicks),
            Step::Nothing => {
                let mut entry = Entry::of(None);
                entry.turn(clicks.saturating_sub(clicks.signum()));
                self.opened_at = self.spot(navigation);
                self.step = Step::Entry(entry);
            }
            _ => {}
        }
    }

    /// Highlights another option of the menu, or the other answer. False: there is neither.
    fn choose(&mut self, clicks: i8) -> bool {
        if let Some(menu) = &mut self.menu {
            menu.turn(clicks);
            return true;
        }
        let is_yes = match &mut self.step {
            Step::Make(_, is_yes) | Step::Remove(_, _, is_yes) | Step::Chosen(_, is_yes) => is_yes,
            Step::Nothing | Step::Entry(_) | Step::Fault(_) | Step::Modified => return false,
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
        if let Some(menu) = &self.menu {
            // It stays while nothing in it can be chosen.
            let (chosen, spot) = (menu.chosen(), self.spot(plan.navigation()));
            if let Some(option) = chosen.and_then(|label| PlanOption::of(label, spot)) {
                self.menu = None;
                self.ask(option);
            }
            return;
        }
        // The other display may have been first in this step.
        self.lose_entry(plan.navigation());
        let spot = self.spot(plan.navigation());
        match core::mem::take(&mut self.step) {
            Step::Entry(entry) => {
                let ident = entry.ident();
                if points.get(ident).is_some() {
                    self.insert(ident, spot, points, plan, here);
                } else if !ident.is_empty() {
                    self.step = Step::Make(ident, true);
                }
            }
            Step::Make(ident, true) => {
                if let Some(at) = here.at {
                    match points.try_make(ident, at) {
                        Ok(()) => self.insert(ident, spot, points, plan, here),
                        Err(MakeError::Full) => self.step = Step::Fault(PlanFault::UserPointsFull),
                        Err(MakeError::Exists) => {
                            self.step = Step::Fault(PlanFault::UserPointExists);
                        }
                        Err(MakeError::Invalid) => self.step = Step::Fault(PlanFault::Invalid),
                    }
                }
            }
            Step::Remove(id, _, true) => self.remove(id, plan, here),
            Step::Chosen(option, true) => self.carry_out(&option.command(), plan, here),
            Step::Make(..) | Step::Remove(..) | Step::Chosen(..) => {}
            Step::Fault(_) | Step::Modified | Step::Nothing => {}
        }
    }

    /// Puts the waypoint of this name before the point at `spot`, where the cursor stays.
    fn insert(
        &mut self,
        ident: Ident,
        spot: Option<Spot>,
        points: &UserPoints,
        plan: &mut FlightPlan,
        here: Here,
    ) {
        let Some(point) = points.get(ident) else {
            return;
        };
        // It stays also where the crew has not turned it yet, or it would be on the new point in an empty plan.
        self.spot = spot;
        let before = match spot {
            Some(Spot::Leg(id)) => Some(id),
            Some(Spot::Room) | None => None,
        };
        let point = NavPoint::new(ident, PointKind::User, point.at);
        self.carry_out(&PlanCommand::Insert { point, before }, plan, here);
        // A point that is refused adds no leg.
        let is_there = self.step == Step::Nothing;
        if let [_, second] = plan.navigation().plan().legs()
            && is_there
            && plan.navigation().active().is_none()
        {
            let id = second.id();
            self.carry_out(&PlanCommand::Activate(id), plan, here);
        }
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
        match plan.carry_out(command, here) {
            // One more, and not as many as there are: the other display may have changed it in this step too.
            Ok(true) => self.known = self.known.wrapping_add(1),
            Ok(false) => {}
            Err(PlanRefusal::Full) => self.step = Step::Fault(PlanFault::Full),
            Err(_) => self.step = Step::Fault(PlanFault::Invalid),
        }
    }

    /// Takes back: a menu or a window closes. Otherwise it asks whether to take out the point at the cursor. False: there
    /// is nothing for it to do.
    pub(crate) fn clear(&mut self, navigation: &Navigation) -> bool {
        if self.menu.take().is_some() || core::mem::take(&mut self.step) != Step::Nothing {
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

    /// The window over the list, if there is one, with the aircraft `here`, where magnetic north lies `east` of
    /// true north.
    pub(crate) fn window(
        &self,
        points: &UserPoints,
        (here, east): (Here, Option<Degrees>),
        is_dark: bool,
    ) -> Option<PlanWindow> {
        let (what, is_yes) = match self.step {
            Step::Nothing => return None,
            Step::Entry(entry) => {
                let point = points.get(entry.ident()).copied();
                let way = point.map(|point| Ahead::straight(point.at, here, east));
                return Some(PlanWindow::Entry {
                    entry,
                    is_dark,
                    point,
                    way: way.unwrap_or_default(),
                });
            }
            Step::Fault(fault) => return Some(PlanWindow::Fault(fault)),
            Step::Modified => return Some(PlanWindow::Modified),
            Step::Make(ident, is_yes) => (PlanQuestion::Make(ident), is_yes),
            Step::Remove(_, ident, is_yes) => (PlanQuestion::Remove(ident), is_yes),
            Step::Chosen(option, is_yes) => (PlanQuestion::Chosen(option), is_yes),
        };
        Some(PlanWindow::Question { what, is_yes })
    }
}

#[cfg(test)]
mod tests;
