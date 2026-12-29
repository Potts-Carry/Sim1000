// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What stands over the list of the flight plan while the crew is at work there.

use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_base::readings::Degrees;
use avionics_plan::Here;

use super::{PlanOption, PlanWork, Step};
use crate::altitude_entry::CrossingAltitude;
use crate::dead_reckoning::Placed;
use crate::leg_name::LegName;
use crate::navigation_status::Ahead;
use crate::setup_page::NumberEntry;
use crate::stored_plans::StoredFault;
use crate::submenu::Submenu;
use crate::waypoint::{Duplicates, Found, Search};

/// What is asked.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PlanQuestion {
    /// Whether to make a waypoint of this name, which nobody knows, where the aircraft is.
    Make(Ident),
    /// Whether to take the point of this name out of the plan.
    Remove(Ident),
    /// Whether to take out a point that lies on the way of the plan at a distance from another one.
    RemoveAlong,
    /// Whether to take away the altitude at the cursor. The other answer is to keep it, or to have the published one back
    /// where the database has another one.
    RemoveAltitude {
        /// That one, in feet.
        published_ft: Option<f64>,
    },
    /// Whether to go down at once, all the way along the plan, to this altitude at this point.
    Down(LegName, CrossingAltitude),
    /// Whether to do this, which the menu offers. The key that takes back asks for the removal of a procedure too.
    Chosen(PlanOption),
}

/// Why the plan stays as it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanFault {
    /// It has as many points as it can have.
    Full,
    /// It cannot be stored, as every place for a stored plan has one.
    NoFreePlace,
    /// It was stored with a procedure that the database does not have any more, and is without it now.
    NoProcedure,
    /// It was stored with a waypoint of the crew that is not there any more.
    NoWaypoint,
    /// The active flight plan has a waypoint of this name at another place, or it is flown to.
    NameFlown,
    /// All 1,000 user waypoint places are already taken.
    UserPointsFull,
    /// A user waypoint with that identifier already exists.
    UserPointExists,
    /// The database may have a waypoint with that identifier and cannot be read there, so none is made.
    DatabaseUnreadable,
    /// Nobody knows where the aircraft is, from where a course would begin.
    NoPosition,
    /// The plan does not allow it. The guide says so of a point that cannot be taken out; that it goes
    /// for one that cannot be put in too is assumed.
    Invalid,
}

impl From<StoredFault> for PlanFault {
    fn from(fault: StoredFault) -> Self {
        match fault {
            StoredFault::Full => Self::NoFreePlace,
            // To store a plan nobody reads the database.
            StoredFault::Invalid | StoredFault::Unreadable => Self::Invalid,
            StoredFault::NoProcedure => Self::NoProcedure,
            StoredFault::NoRoom => Self::Full,
            StoredFault::NoWaypoint => Self::NoWaypoint,
        }
    }
}

/// The window over the list.
#[expect(
    clippy::large_enum_variant,
    reason = "nothing here allocates, and there is one window at a time"
)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PlanWindow {
    /// A waypoint is being entered.
    Entry {
        /// The letters.
        search: Search,
        /// The cursor is in the dark half of its flashing.
        is_dark: bool,
        /// The waypoint that it has found.
        found: Option<Found>,
        /// The way straight to it.
        way: Placed<Ahead>,
        /// The lists of waypoints over the window, of which the highlighted one stands in it.
        lists: Option<Submenu>,
    },
    /// Several waypoints have the identifier that was entered.
    Duplicates {
        /// These.
        all: Duplicates,
        /// The way to the one that is highlighted.
        way: Placed<Ahead>,
    },
    /// A distance is being entered at which a new point lies on the way of the plan.
    Along {
        /// The point from which it is measured.
        of: Ident,
        /// The nautical miles: below zero before that point.
        nm: NumberEntry,
        /// The cursor is in the dark half of its flashing.
        is_dark: bool,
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

impl PlanWork {
    /// The window over the list, if there is one, with the aircraft where `ground` has it, and how far the
    /// north of the display lies to the east of true north there.
    pub(crate) fn window(
        &self,
        ground: Placed<(Here, Option<Degrees>)>,
        is_dark: bool,
    ) -> Option<PlanWindow> {
        let way = |to: Option<LatLon>| {
            let straight = |(here, east)| to.map(|to| Ahead::straight(to, here, east));
            ground.map(straight).transpose().unwrap_or_default()
        };
        let (what, is_yes) = match self.step {
            // The comment is written where the name stands.
            Step::Nothing | Step::Comment(_) => return None,
            Step::Entry(search, found) => {
                return Some(PlanWindow::Entry {
                    search,
                    is_dark,
                    found,
                    way: way(found.map(|found| found.waypoint.at)),
                    lists: None,
                });
            }
            Step::Lists(lists) => {
                let chosen = lists.chosen().copied();
                return Some(PlanWindow::Entry {
                    search: Search::whole(chosen.map(|chosen| chosen.ident)),
                    is_dark: false,
                    found: chosen.map(Found::alone),
                    way: way(chosen.map(|chosen| chosen.at)),
                    lists: Some(lists.shown),
                });
            }
            Step::Duplicates(all) => {
                let way = way(all.chosen().map(|chosen| chosen.at));
                return Some(PlanWindow::Duplicates { all, way });
            }
            Step::Along(entry) => {
                let (of, nm) = (entry.ident, entry.nm);
                return Some(PlanWindow::Along { of, nm, is_dark });
            }
            Step::Fault(fault) => return Some(PlanWindow::Fault(fault)),
            Step::Modified => return Some(PlanWindow::Modified),
            Step::Make(ident, is_yes) => (PlanQuestion::Make(ident), is_yes),
            // What is entered stands where the altitude does.
            Step::Altitude(_, step) => step.question()?,
            Step::Remove(_, question, is_yes) | Step::Down(_, question, is_yes) => {
                (question, is_yes)
            }
            Step::Chosen(option, is_yes) => (PlanQuestion::Chosen(option), is_yes),
        };
        Some(PlanWindow::Question { what, is_yes })
    }
}
