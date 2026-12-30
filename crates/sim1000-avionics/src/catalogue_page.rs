// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page with the list of the stored flight plans: what is chosen and asked there.
//!
//! Not here yet: the enroute safe altitude, and what comes from a card or from another device.

use avionics_base::navdata::ProcedureKind;
use avionics_base::time::Time;
use avionics_plan::Here;

use crate::flight_plan::FlightPlan;
use crate::map::Viewed;
use crate::stored_plans::{PLANS, PlanInfo, PlanName, StoredFault, StoredPlans, is_fresh};
use crate::waypoint::Index;

/// How many lines of the list the page shows, as in 02177-03b#fig-5-43.
pub const LINES: usize = 12;

/// The page, by its name in the window of the page groups.
pub(crate) const CATALOGUE: &str = "Flight Plan Catalog";

/// The title of the page while a plan is opened from the list.
pub(crate) const STORED: &str = "Stored Flight Plan";

/// What the page asks. Its plans are counted from one here, as the list counts them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatalogueQuestion {
    /// Whether to fly the plan at the cursor in the place of the active one.
    Activate,
    /// The same with a third answer, by which it is opened instead.
    ActivateOrEdit,
    /// Whether to turn it round and fly it.
    Invert,
    /// Whether to store it a second time at this place.
    Copy(usize),
    /// Whether to delete this plan.
    Delete(usize),
    /// Whether to delete all of them.
    DeleteAll,
}

/// An answer to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// It is done.
    Ok,
    /// It is not.
    Cancel,
    /// The plan is opened.
    Edit,
}

impl Answer {
    /// The answers to `question`, from the left.
    #[must_use]
    pub const fn all(question: CatalogueQuestion) -> &'static [Self] {
        match question {
            CatalogueQuestion::ActivateOrEdit => &[Self::Ok, Self::Cancel, Self::Edit],
            _ => &[Self::Ok, Self::Cancel],
        }
    }

    /// The one so many clicks clockwise, and not beyond the ends.
    fn turned(self, question: CatalogueQuestion, clicks: i8) -> Self {
        let all = Self::all(question);
        let place = all.iter().position(|answer| *answer == self);
        let to = place.map(|place| place.saturating_add_signed(isize::from(clicks)));
        let to = to.map(|to| to.min(all.len().saturating_sub(1)));
        to.and_then(|to| all.get(to)).copied().unwrap_or(self)
    }
}

/// What the page shows.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CataloguePage {
    /// How many places have a plan, and how many are free.
    pub used: usize,
    /// How many are free.
    pub free: usize,
    /// What the plans in the lines are called, from the top. None: the place is free.
    pub lines: [Option<PlanName>; LINES],
    /// How many places are above the first line.
    pub above: usize,
    /// The place on which the cursor stands, counted from the first of all, while it is on.
    pub cursor: Option<usize>,
    /// The cursor is in the dark half of its flashing.
    pub is_dark: bool,
    /// What there is to tell of the plan there.
    pub info: Option<PlanInfo>,
    /// What is asked, and which answer is highlighted.
    pub question: Option<(CatalogueQuestion, Answer)>,
    /// Why nothing was done.
    pub fault: Option<StoredFault>,
}

/// What the page shows above the list while a plan is opened.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StoredPage {
    /// The number of its place, counted from one.
    pub number: usize,
    /// The cursor stands on the number, and is in the lit half of its flashing.
    pub is_lit: bool,
    /// As on the page with the list.
    pub question: Option<(CatalogueQuestion, Answer)>,
    /// The same.
    pub fault: Option<StoredFault>,
}

/// The plan at the cursor, as of so many changes of the plans.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Seen {
    place: usize,
    /// The number of the plan that was open.
    opened: Option<u32>,
    changes: u32,
    at: Time,
    info: Option<PlanInfo>,
}

/// What the display remembers of its page.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Work {
    /// The place on which the cursor stands, or stood last.
    place: usize,
    has_cursor: bool,
    question: Option<(CatalogueQuestion, Answer)>,
    fault: Option<StoredFault>,
    /// None while nobody has looked.
    seen: Option<Seen>,
    used: usize,
    /// The first free place.
    free: Option<usize>,
    /// The crew has just chosen to open the plan at this place.
    opens: Option<usize>,
    /// The number of the plan that is open.
    pub(crate) opened: Option<u32>,
    /// The page with that plan has its cursor: on the number, unless it is on the name or in the list.
    pub(crate) is_on_plan: bool,
    /// The crew has just chosen to load a procedure of this kind into it.
    loads: Option<ProcedureKind>,
}

/// What a softkey or an option of the menu does.
enum Offered {
    Asks(CatalogueQuestion),
    Opens(usize),
    Refused(StoredFault),
}

impl Work {
    /// The page was left: the cursor goes with whatever was asked or said. Its place stays, which is assumed.
    pub(crate) const fn leave(&mut self) {
        self.close();
        self.has_cursor = false;
        self.drop_unconfirmed();
    }

    /// The plan that was open is closed, and the list has its cursor there.
    pub(crate) const fn close(&mut self) {
        self.opened = None;
    }

    /// The place of the plan that the crew has just chosen to open, once.
    pub(crate) const fn take_opens(&mut self) -> Option<usize> {
        self.opens.take()
    }

    /// The crew chooses to load a procedure of this `kind` into the plan that is open.
    pub(crate) const fn load(&mut self, kind: ProcedureKind) {
        self.loads = Some(kind);
    }

    /// The kind of the procedure that the crew has just chosen to load, once.
    pub(crate) const fn take_loads(&mut self) -> Option<ProcedureKind> {
        self.loads.take()
    }

    /// The plan at `place` is open now, known by this number.
    pub(crate) const fn open(&mut self, place: usize, number: u32) {
        self.has_cursor = true;
        self.place = place;
        self.opened = Some(number);
        self.is_on_plan = true;
    }

    /// Says why nothing was opened or stored.
    pub(crate) const fn refuse(&mut self, fault: StoredFault) {
        self.question = None;
        self.fault = Some(fault);
    }

    /// Whether something is asked or said.
    pub(crate) const fn is_asking(&self) -> bool {
        self.question.is_some() || self.fault.is_some()
    }

    /// What is asked or said goes, because something else opens over the page. The cursor stays. Basis: assumed.
    pub(crate) const fn drop_unconfirmed(&mut self) {
        self.question = None;
        self.fault = None;
    }

    /// Looks at the plan at the cursor, unless that is known. A plan can also change on the other display, or
    /// because the flight was taken back and the plans were not. What was asked before that goes, which is assumed:
    /// it may have been of another plan. True: it has gone now.
    ///
    /// While a plan is open the cursor is on that, wherever it was stored last. Of a blank one there is nothing to
    /// tell, whatever lies at its place.
    pub(crate) fn look(&mut self, stored: &mut StoredPlans, index: Index<'_>, now: Time) -> bool {
        let opened = self.opened.and_then(|number| stored.opened_at(number));
        let is_blank = opened.is_some_and(|(_, name)| name.is_none());
        self.place = opened.map_or(self.place, |(place, _)| place);
        let (place, opened, changes) = (self.place, self.opened, stored.changes());
        let is_known = |seen: &Seen| {
            let is_same = (seen.place, seen.opened, seen.changes) == (place, opened, changes);
            is_same && is_fresh(seen.at, now)
        };
        if self.seen.as_ref().is_some_and(is_known) {
            return false;
        }
        let is_other = self.seen.is_some_and(|seen| seen.changes != changes);
        let is_lost = is_other && self.question.take().is_some();
        (self.used, self.free) = (stored.used(), stored.free());
        self.seen = Some(Seen {
            place,
            opened,
            changes,
            at: now,
            info: stored.info(place, index).filter(|_| !is_blank),
        });
        is_lost
    }

    /// What there is to tell of the plan at the cursor.
    fn info(&self) -> Option<PlanInfo> {
        self.seen.filter(|_| self.has_cursor)?.info
    }

    /// The plan that the map shows: the one that is open, or that at the cursor.
    pub(crate) fn seen_on_map(&self, stored: &mut StoredPlans) -> Option<Viewed> {
        if let Some(number) = self.opened {
            let changes = stored.opened(number)?.changes();
            return Some(Viewed::Opened { number, changes });
        }
        let (place, changes) = (self.place, stored.changes());
        self.info().map(|_| Viewed::Stored { place, changes })
    }

    /// Whether the knobs belong to the page.
    pub(crate) const fn is_working(&self) -> bool {
        self.has_cursor || self.is_asking()
    }

    /// Pushes the knob: the cursor comes, or goes with whatever was not confirmed.
    pub(crate) const fn push(&mut self) {
        let had = self.is_working();
        self.leave();
        self.has_cursor = !had;
    }

    /// Turns a ring: to the other answer, or to another line. Both rings do the same, as the guide names none of
    /// them, and stop at the first place and at the last. Basis: assumed.
    pub(crate) fn turn(&mut self, clicks: i8) {
        if let Some((question, answer)) = &mut self.question {
            *answer = answer.turned(*question, clicks);
        } else if self.fault.is_none() {
            let to = self.place.saturating_add_signed(isize::from(clicks));
            self.place = to.min(PLANS.saturating_sub(1));
        }
    }

    /// What the softkey or the option of the menu with this label does. None: it cannot be chosen now. All plans are
    /// deleted only while the aircraft `is_on_ground`.
    fn offer(&self, label: &str, is_on_ground: bool) -> Option<Offered> {
        let number = |place: usize| place.saturating_add(1);
        let to_free = |does: fn(usize) -> Offered| {
            let full = || Offered::Refused(StoredFault::Full);
            self.free.map_or_else(full, does)
        };
        let question = match label {
            // Without a memory nobody has looked into it.
            _ if self.seen.is_none() => return None,
            "New" | "Create New Flight Plan" => return Some(to_free(Offered::Opens)),
            "Delete All" if self.used > 0 && is_on_ground => CatalogueQuestion::DeleteAll,
            // All others are for the plan at the cursor.
            _ if self.info().is_none() => return None,
            "Activate" | "Activate Flight Plan" => CatalogueQuestion::Activate,
            "Invert" | "Invert & Activate FPL?" => CatalogueQuestion::Invert,
            "Edit" | "Edit Flight Plan" => return Some(Offered::Opens(self.place)),
            "Copy" | "Copy Flight Plan" => {
                let copy = |to: usize| Offered::Asks(CatalogueQuestion::Copy(to.saturating_add(1)));
                return Some(to_free(copy));
            }
            "Delete" | "Delete Flight Plan" => CatalogueQuestion::Delete(number(self.place)),
            _ => return None,
        };
        Some(Offered::Asks(question))
    }

    /// Whether the softkey or the option with this label does something now.
    pub(crate) fn offers(&self, label: &str, is_on_ground: bool) -> bool {
        self.offer(label, is_on_ground).is_some()
    }

    /// Does what the softkey or the option with this label does: it opens a plan, or asks with the answer highlighted
    /// that does it, or says why it cannot be. False: it does nothing now.
    pub(crate) fn choose(&mut self, label: &str, is_on_ground: bool) -> bool {
        let Some(offered) = self.offer(label, is_on_ground) else {
            return false;
        };
        self.drop_unconfirmed();
        match offered {
            Offered::Asks(question) => self.question = Some((question, Answer::Ok)),
            Offered::Opens(place) => self.opens = Some(place),
            Offered::Refused(fault) => self.fault = Some(fault),
        }
        true
    }

    /// Takes back: a notice or a question goes. Otherwise it asks whether to delete the plan at the cursor.
    pub(crate) fn clear(&mut self) {
        if self.fault.take().is_none() && self.question.take().is_none() {
            self.choose("Delete", false);
        }
    }

    /// Confirms the answer that is highlighted. Without a question it asks whether to fly or to open the plan at the
    /// cursor, and without one there it opens a blank one. The `active` plan gives way to one that is flown, with the
    /// aircraft `here`.
    pub(crate) fn enter(
        &mut self,
        stored: &mut StoredPlans,
        active: &mut FlightPlan,
        (here, is_on_ground): (Here, bool),
        index: Index<'_>,
    ) {
        if self.fault.take().is_some() {
            return;
        }
        let Some((question, answer)) = self.question.take() else {
            if self.info().is_some() {
                self.question = Some((CatalogueQuestion::ActivateOrEdit, Answer::Ok));
            } else {
                self.choose("New", is_on_ground);
            }
            return;
        };
        match answer {
            Answer::Ok => {}
            Answer::Cancel => return,
            Answer::Edit => {
                self.opens = Some(self.place);
                return;
            }
        }
        let done = match question {
            CatalogueQuestion::Activate | CatalogueQuestion::ActivateOrEdit => {
                active.fly_stored(stored, (self.place, false), here, index)
            }
            CatalogueQuestion::Invert => active.fly_stored(stored, (self.place, true), here, index),
            CatalogueQuestion::Copy(_) => stored.copy(self.place).map(|_| ()),
            CatalogueQuestion::Delete(_) => stored.delete(self.place),
            CatalogueQuestion::DeleteAll => {
                // It may have taken off since it was asked.
                if is_on_ground {
                    stored.delete_all();
                }
                Ok(())
            }
        };
        self.fault = done.err();
    }

    /// What the page shows above the list of the plan that is open.
    pub(crate) const fn stored_page(&self, is_lit: bool) -> StoredPage {
        StoredPage {
            number: self.place.saturating_add(1),
            is_lit,
            question: self.question,
            fault: self.fault,
        }
    }

    /// What the page shows. The line of the cursor is always among those shown.
    pub(crate) fn page(&self, stored: &StoredPlans, is_dark: bool) -> CataloguePage {
        let above = self.place.saturating_add(1).saturating_sub(LINES);
        let mut lines = [None; LINES];
        for (line, place) in lines.iter_mut().zip(above..PLANS) {
            *line = stored.name(place).copied();
        }
        CataloguePage {
            used: self.used,
            free: PLANS.saturating_sub(self.used),
            lines,
            above,
            cursor: self.has_cursor.then_some(self.place),
            is_dark,
            info: self.info(),
            question: self.question,
            fault: self.fault,
        }
    }
}
