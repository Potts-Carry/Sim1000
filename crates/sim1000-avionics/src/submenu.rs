// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The lists out of which the crew takes a waypoint without entering its name. The small ring of the knob opens
//! them where it is turned to the left on an empty entry: 02177-03b#s5-5-adding-waypoints.
//!
//! Not here yet: the points of an airway, for a waypoint that belongs to one.

use core::ops::ControlFlow;

use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_base::navdata::{NavPoint, PointKind};
use avionics_plan::LegId;

use crate::around::Around;
use crate::nearest::{MOST, Nobody};
use crate::waypoint::Waypoint;

mod recent;

pub(crate) use recent::Recent;

/// So many waypoints are in sight at a time: 02177-03b#fig-5-48.
pub const LINES: usize = 4;

/// Which waypoints are listed, in the order in which the knob goes through them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum List {
    /// Those of the active flight plan, while one of its legs is flown.
    Plan,
    /// The nearest airports.
    Nearest,
    /// Those that the crew has taken last.
    Recent,
    /// Those that the crew has made.
    User,
}

impl List {
    /// All of them.
    pub const ALL: [Self; 4] = [Self::Plan, Self::Nearest, Self::Recent, Self::User];

    /// What the list is called.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Plan => "Flight Plan",
            Self::Nearest => "Nearest",
            Self::Recent => "Recent",
            Self::User => "User",
        }
    }

    /// The list so many clicks further on, and not beyond the first and the last.
    fn turned(self, clicks: i8) -> Self {
        let place = Self::ALL.iter().position(|list| *list == self);
        let last = Self::ALL.len().saturating_sub(1);
        let to = place
            .unwrap_or_default()
            .saturating_add_signed(clicks.into());
        Self::ALL.get(to.min(last)).copied().unwrap_or(self)
    }
}

/// A waypoint of a list.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Listed {
    pub(crate) waypoint: Waypoint,
    /// The leg of the plan that leads there, where the list is that of the plan.
    pub(crate) leg: Option<LegId>,
}

/// What becomes of the lists when the crew confirms.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Taken {
    /// This waypoint is meant.
    It(Listed),
    /// None is highlighted, and the lists close. Basis: assumed.
    Nothing,
    /// The highlighted one is no longer there. The list is as it is now, with the cursor on its name.
    Changed(Lists),
}

/// What is shown of the lists over the window of a waypoint.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Submenu {
    /// The one that is open.
    pub list: List,
    /// The identifiers in sight.
    pub lines: [Option<Ident>; LINES],
    /// How many are above the first line.
    pub above: usize,
    /// How many there are.
    pub all: usize,
    /// The one that is highlighted, counted from the first of all. None: the cursor is on the name of the list.
    pub selected: Option<usize>,
    /// Why the list of the nearest is empty.
    pub nobody: Option<Nobody>,
    /// The database has more near there that cannot be read.
    pub may_lack: bool,
}

/// The lists while one of them is open.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Lists {
    pub(crate) shown: Submenu,
    chosen: Option<Listed>,
    /// Where the aircraft was when the lists were opened: the nearest keep their order while the crew chooses.
    near: Option<LatLon>,
}

impl Lists {
    /// Opens the first of the lists, with the cursor on its name.
    pub(crate) fn open(around: &Around<'_>) -> Self {
        Self::of(List::Plan, around.here.at).read(None, around)
    }

    const fn of(list: List, near: Option<LatLon>) -> Self {
        Self {
            shown: Submenu {
                list,
                lines: [None; LINES],
                above: 0,
                all: 0,
                selected: None,
                nobody: None,
                may_lack: false,
            },
            chosen: None,
            near,
        }
    }

    /// The waypoint that is highlighted.
    pub(crate) fn chosen(&self) -> Option<&Waypoint> {
        self.chosen.as_ref().map(|listed| &listed.waypoint)
    }

    /// The leg of the plan that leads to it, where the list is that of the plan.
    pub(crate) fn chosen_leg(&self) -> Option<LegId> {
        self.chosen.as_ref()?.leg
    }

    /// Turns the small ring: to another list, on whose name the cursor stands then. Basis of that: assumed.
    pub(crate) fn small(&mut self, clicks: i8, around: &Around<'_>) {
        let list = self.shown.list.turned(clicks);
        if list != self.shown.list {
            *self = Self::of(list, self.near).read(None, around);
        }
    }

    /// Turns the large ring: to another waypoint, not beyond the last, and from the first back to the name of the
    /// list. Basis of both: assumed.
    pub(crate) fn large(&mut self, clicks: i8, around: &Around<'_>) {
        let place = self.place(around).or(self.shown.selected);
        // The name of the list has the first place, and the waypoints those behind it.
        let place = place.map_or(0, |place| place.saturating_add(1));
        let to = place.saturating_add_signed(clicks.into());
        *self = self.read(to.checked_sub(1), around);
    }

    /// Confirms the one that is highlighted, if it is still in the list.
    pub(crate) fn confirm(&self, around: &Around<'_>) -> Taken {
        match (self.chosen, self.place(around)) {
            (None, _) => Taken::Nothing,
            (Some(chosen), Some(_)) => Taken::It(chosen),
            // Any other one in its place is one that the crew has not chosen.
            (Some(_), None) => Taken::Changed(self.read(None, around)),
        }
    }

    /// Where the highlighted one stands in the list as it is now. What the other display does can move it.
    fn place(&self, around: &Around<'_>) -> Option<usize> {
        let chosen = self.chosen?;
        let (mut all, mut place) = (0_usize, None);
        let (nobody, _) = self.each(around, |ident, listed| {
            if place.is_none() && ident == chosen.waypoint.ident && listed() == chosen {
                place = Some(all);
            }
            all = all.saturating_add(1);
        });
        // What the database gave before it failed is not the list.
        place.filter(|_| nobody.is_none())
    }

    /// The list as it is now, with the one at the place `selected` highlighted, or the last where there are fewer.
    fn read(&self, selected: Option<usize>, around: &Around<'_>) -> Self {
        let read = self.read_once(selected, around);
        match selected {
            Some(place) if place >= read.shown.all => {
                self.read_once(read.shown.all.checked_sub(1), around)
            }
            _ => read,
        }
    }

    fn read_once(&self, selected: Option<usize>, around: &Around<'_>) -> Self {
        // The window follows the cursor and does not move without need.
        let above = selected.map_or(0, |place| {
            let lowest = place.saturating_sub(LINES.saturating_sub(1));
            self.shown.above.clamp(lowest, place)
        });
        let mut read = Self::of(self.shown.list, self.near);
        read.shown.above = above;
        read.shown.selected = selected;
        let (nobody, may_lack) = self.each(around, |ident, listed| read.put(ident, listed));
        if nobody == Some(Nobody::Unreadable) {
            // What the database gave before it failed need not be the nearest.
            read = Self::of(self.shown.list, self.near);
        }
        read.shown.nobody = nobody;
        read.shown.may_lack = may_lack;
        read
    }

    fn put(&mut self, ident: Ident, listed: &dyn Fn() -> Listed) {
        let shown = &mut self.shown;
        let line = shown.all.checked_sub(shown.above);
        if let Some(line) = line.and_then(|line| shown.lines.get_mut(line)) {
            *line = Some(ident);
        }
        if shown.selected == Some(shown.all) {
            self.chosen = Some(listed());
        }
        shown.all = shown.all.saturating_add(1);
    }

    /// Goes through all waypoints of the list. Of the nearest it tells why there is none, and whether one may be
    /// missing.
    fn each(
        &self,
        around: &Around<'_>,
        mut put: impl FnMut(Ident, &dyn Fn() -> Listed),
    ) -> (Option<Nobody>, bool) {
        let alone = |waypoint| Listed {
            waypoint,
            leg: None,
        };
        match self.shown.list {
            List::Plan => {
                let navigation = around.active().navigation();
                let is_flown = navigation.active_place().is_some();
                let legs = navigation.plan().legs().iter();
                for leg in legs.filter(|_| is_flown) {
                    if let Some(point) = leg.ends_at() {
                        put(point.ident, &|| Listed {
                            waypoint: planned(point, around),
                            leg: Some(leg.id()),
                        });
                    }
                }
            }
            List::Nearest => {
                return self.each_near(around, |ident, waypoint| {
                    put(ident, &|| alone(waypoint()));
                });
            }
            List::Recent => {
                for waypoint in around.recent.all(around.points) {
                    put(waypoint.ident, &|| alone(waypoint));
                }
            }
            List::User => {
                for point in around.points.all() {
                    put(point.ident, &|| alone(Waypoint::of_the_crew(point)));
                }
            }
        }
        (None, false)
    }

    fn each_near(
        &self,
        around: &Around<'_>,
        mut put: impl FnMut(Ident, &dyn Fn() -> Waypoint),
    ) -> (Option<Nobody>, bool) {
        let Some(near) = self.near else {
            return (Some(Nobody::NoPosition), false);
        };
        let mut is_empty = true;
        let database = around.database;
        let searched = database.nearest_airports(near, &around.airports, MOST, &mut |airport| {
            is_empty = false;
            put(airport.point.ident, &|| {
                Waypoint::of_the_database(&airport.point, database)
            });
            ControlFlow::Continue(())
        });
        match searched {
            Err(_) => (Some(Nobody::Unreadable), false),
            Ok(found) if is_empty && found.left_out > 0 => (Some(Nobody::Unreadable), false),
            Ok(found) if is_empty && !found.covered => (Some(Nobody::NoneListed), false),
            Ok(_) if is_empty => (Some(Nobody::NoneNear), false),
            Ok(found) => (None, found.left_out > 0),
        }
    }
}

/// A point of the plan. One of the crew has its comment, unless the crew has moved it since.
fn planned(point: &NavPoint, around: &Around<'_>) -> Waypoint {
    let own = around.points.get(point.ident);
    let own = own.filter(|own| point.kind == PointKind::User && own.at == point.at);
    own.map_or_else(
        || Waypoint::of_the_database(point, around.database),
        Waypoint::of_the_crew,
    )
}

/// Whether the two are the same waypoint: one of the crew goes by its identifier, wherever it lies now.
fn is_same(one: &Waypoint, other: &Waypoint) -> bool {
    let is_own = one.kind == PointKind::User;
    (one.ident, one.kind) == (other.ident, other.kind) && (is_own || one.at == other.at)
}

#[cfg(test)]
mod tests;
