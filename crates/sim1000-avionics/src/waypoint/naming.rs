// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The name of a waypoint that is entered in a field of a page.

use super::{Confirmed, Duplicates, Found, Index, Waypoint};
use crate::dead_reckoning::Placed;
use crate::flight_plan::reckoned::Whereabouts;
use crate::navigation_status::Ahead;
use crate::setup::North;
use crate::user_page::Entry;

/// What the letters that the crew enters have led to so far.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Naming {
    found: Option<Found>,
    duplicates: Option<Duplicates>,
}

/// What comes of it when the crew confirms. Neither: what is there stays to be corrected, or the crew has to choose
/// among several first.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Settled {
    /// The one that is meant.
    pub(crate) waypoint: Option<Waypoint>,
    /// The name of another one that is found now. It is shown first, as the crew has not seen it.
    pub(crate) name: Option<Entry>,
}

impl Naming {
    /// Turns the letter at the cursor of `name`, or begins one, which goes on as the waypoint does that is found.
    pub(crate) fn turn(&mut self, name: Option<Entry>, clicks: i8, index: Index<'_>) -> Entry {
        let mut name = name.unwrap_or_else(|| Entry::of(None));
        name.turn(clicks);
        self.found = index.follow(&mut name);
        name
    }

    /// Highlights another one of several waypoints with the same name. False: none are shown.
    pub(crate) fn turn_duplicates(&mut self, clicks: i8, index: Index<'_>) -> bool {
        let Some(all) = &mut self.duplicates else {
            return false;
        };
        if let Some(now) = index.turned(all, clicks) {
            *all = now;
        }
        true
    }

    /// Confirms the one that is highlighted among several. None: none are shown.
    pub(crate) fn enter_duplicates(&mut self, index: Index<'_>) -> Option<Settled> {
        let all = self.duplicates.take()?;
        Some(self.settle(index.confirm_of(&all)))
    }

    /// Confirms the name that stands there.
    pub(crate) fn enter(&mut self, name: Entry, index: Index<'_>) -> Settled {
        self.settle(index.confirm(name.ident(), self.found.as_ref()))
    }

    fn settle(&mut self, what: Confirmed) -> Settled {
        let mut settled = Settled::default();
        match what {
            Confirmed::It(waypoint) => settled.waypoint = Some(waypoint),
            Confirmed::Several(all) => self.duplicates = Some(all),
            Confirmed::Another(found) => {
                settled.name = Some(Entry::of(Some(found.waypoint.ident)));
                self.found = Some(found);
            }
            Confirmed::Nobody | Confirmed::Unreadable => {}
        }
        settled
    }

    /// Takes the window with several of one name away. False: there is none.
    pub(crate) const fn clear(&mut self) -> bool {
        self.duplicates.take().is_some()
    }

    /// The waypoints among which the crew has to choose.
    pub(crate) const fn duplicates(&self) -> Option<Duplicates> {
        self.duplicates
    }

    /// The way to the one of them that is highlighted, from the `ground` where the aircraft is.
    pub(crate) fn way(&self, ground: Placed<Whereabouts>, north: North) -> Placed<Ahead> {
        ground.map(|ground| {
            let ground = ground.seen_from(north);
            let to = self.duplicates.as_ref().and_then(Duplicates::chosen);
            to.map(|to| Ahead::straight(to.at, ground.here(), ground.east.valid()))
                .unwrap_or_default()
        })
    }
}
