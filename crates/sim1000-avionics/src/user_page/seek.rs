// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The search for a waypoint from which the place of another one is told, in the window in which one of the flight
//! plan is looked for. Basis: assumed, for the guide has the knobs enter an identifier and shows no window.

use avionics_base::earth::LatLon;
use avionics_base::readings::Degrees;
use avionics_plan::Here;

use super::Entry;
use crate::around::Around;
use crate::dead_reckoning::Placed;
use crate::navigation_status::Ahead;
use crate::plan_work::PlanWindow;
use crate::submenu::{Lists, Taken};
use crate::waypoint::{Confirmed, Duplicates, Found, Search, Waypoint};

/// The window, with what is entered or chosen in it.
#[expect(
    clippy::large_enum_variant,
    reason = "nothing here allocates, and there is one window at a time"
)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Seek {
    Entry(Search, Option<Found>),
    Lists(Lists),
    Duplicates(Duplicates),
}

/// What comes of it when the crew confirms.
#[expect(
    clippy::large_enum_variant,
    reason = "nothing here allocates, and there is one answer at a time"
)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Sought {
    /// This one is meant.
    It(Waypoint),
    /// Not yet one: the window stays, as it is now.
    Nothing,
    /// The database cannot be read there, and may have it.
    Unreadable,
}

impl Seek {
    /// An entry without a letter.
    fn blank() -> Self {
        Self::Entry(Search::of(Entry::of(None)), None)
    }

    /// Opens it with the first click of the small ring, as in the flight plan: to the right an empty entry, which the
    /// other clicks turn, and to the left the lists.
    pub(super) fn open(clicks: i8, around: &Around<'_>) -> Self {
        let mut open = Self::blank();
        open.small(clicks.saturating_sub(clicks.signum().max(0)), around);
        open
    }

    pub(super) fn large(&mut self, clicks: i8, around: &Around<'_>) {
        match self {
            Self::Entry(search, found) => search.go(clicks, found.as_ref()),
            Self::Lists(lists) => lists.large(clicks, around),
            Self::Duplicates(all) => {
                *all = around.index().turned(all, clicks).unwrap_or(*all);
            }
        }
    }

    pub(super) fn small(&mut self, clicks: i8, around: &Around<'_>) {
        match self {
            _ if clicks == 0 => {}
            Self::Entry(search, _) if clicks < 0 && search.is_blank() => {
                *self = Self::Lists(Lists::open(around));
            }
            Self::Entry(search, found) => *found = search.turn(clicks, around.index()),
            Self::Lists(lists) => lists.small(clicks, around),
            Self::Duplicates(_) => self.large(clicks, around),
        }
    }

    /// Takes back: the lists leave an empty entry. False: the window closes.
    pub(super) fn clear(&mut self) -> bool {
        let has_lists = matches!(self, Self::Lists(_));
        if has_lists {
            *self = Self::blank();
        }
        has_lists
    }

    /// Confirms what is entered or highlighted. Of several with one name the crew chooses.
    pub(super) fn enter(&mut self, around: &Around<'_>) -> Sought {
        let index = around.index();
        match self {
            // One that is found by its name or its city is the one that is shown.
            Self::Entry(search, found) if !search.is_by_ident() => match found {
                Some(found) => Sought::It(found.waypoint),
                None if search.may_be_there(index) => Sought::Unreadable,
                None => Sought::Nothing,
            },
            Self::Entry(search, found) => {
                let answer = index.confirm(search.ident.ident(), found.as_ref());
                self.follow(answer)
            }
            Self::Lists(lists) => {
                match lists.confirm(around) {
                    Taken::It(listed) => return Sought::It(listed.waypoint),
                    Taken::Nothing => *self = Self::blank(),
                    Taken::Changed(now) => *lists = now,
                }
                Sought::Nothing
            }
            Self::Duplicates(all) => {
                let answer = index.confirm_of(all);
                self.follow(answer)
            }
        }
    }

    fn follow(&mut self, answer: Confirmed) -> Sought {
        match answer {
            Confirmed::It(waypoint) => return Sought::It(waypoint),
            Confirmed::Unreadable => return Sought::Unreadable,
            Confirmed::Several(all) => *self = Self::Duplicates(all),
            // It is shown first, as the crew has not seen it.
            Confirmed::Another(now) => {
                if let Self::Entry(_, found) = self {
                    *found = Some(now);
                }
            }
            Confirmed::Nobody => {
                if matches!(self, Self::Duplicates(_)) {
                    *self = Self::blank();
                }
            }
        }
        Sought::Nothing
    }

    /// The window as it is shown, with the aircraft where `ground` has it, and how far the north of the display lies to
    /// the east of true north there.
    pub(super) fn window(
        &self,
        ground: Placed<(Here, Option<Degrees>)>,
        is_dark: bool,
    ) -> PlanWindow {
        let way = |to: Option<LatLon>| {
            let straight = |(here, east)| to.map(|to| Ahead::straight(to, here, east));
            ground.map(straight).transpose().unwrap_or_default()
        };
        match self {
            Self::Entry(search, found) => PlanWindow::Entry {
                search: *search,
                is_dark,
                found: *found,
                way: way(found.map(|found| found.waypoint.at)),
                lists: None,
            },
            Self::Lists(lists) => {
                let chosen = lists.chosen().copied();
                PlanWindow::Entry {
                    search: Search::whole(chosen.map(|chosen| chosen.ident)),
                    is_dark: false,
                    found: chosen.map(Found::alone),
                    way: way(chosen.map(|chosen| chosen.at)),
                    lists: Some(lists.shown),
                }
            }
            Self::Duplicates(all) => PlanWindow::Duplicates {
                all: *all,
                way: way(all.chosen().map(|chosen| chosen.at)),
            },
        }
    }
}
