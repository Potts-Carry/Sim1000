// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window in which the crew chooses a waypoint to fly to direct. Both displays have one, and each its own.
//!
//! Not here yet: a hold there, and the map around the waypoint. The box of the map is empty, and the cursor passes over
//! the button.

use avionics_base::earth::LatLon;
use avionics_base::navdata::NavDb;
use avionics_plan::LegId;

use crate::around::Around;
use crate::dead_reckoning::Placed;
use crate::flight_plan::reckoned::Whereabouts;
use crate::flight_plan::{Destination, FlightPlan};
use crate::hold_window::HoldWork;
use crate::menu::Menu;
use crate::navigation_status::Ahead;
use crate::plan_work::PlanFault;
use crate::setup::North;
use crate::submenu::{Lists, Submenu};
use crate::unit::Act;
use crate::user_page::Entry;
use crate::waypoint::{Duplicates, Field, Found, Index, Search, Waypoint};

mod confirmed;
mod course;
mod crossing;
mod options;
mod pointed;

pub use course::CourseEntry;
pub use crossing::{Crossing, CrossingEntry};
use options::Options;

/// Where the cursor of the window stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Cursor {
    /// In a field of the waypoint, which its search tells.
    #[default]
    Waypoint,
    /// On the altitude at the waypoint.
    Altitude,
    /// On the distance before it where that altitude is to be reached.
    Before,
    /// On the course.
    Course,
    /// On the button that begins to fly there.
    Activate,
    /// On the button that opens the `Hold at` window for that waypoint (`FPL-155`).
    Hold,
}

/// Outcome of handling one action inside [`DirectTo`].
#[expect(
    clippy::large_enum_variant,
    reason = "zero-alloc Copy outcome; at most one exists per step"
)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum DirectOutcome {
    /// Keep the `Direct To` window open.
    Stay,
    /// Close the `Direct To` window.
    Close,
    /// Replace `Direct To` with the `Hold at` window for this waypoint.
    OpenHold(HoldWork),
}

/// What stands over the window.
#[expect(
    clippy::large_enum_variant,
    reason = "nothing here allocates, and there is one at a time"
)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Over {
    /// Several waypoints have the identifier that was entered.
    Duplicates(Duplicates),
    /// The plan does not allow it, or the course cannot be flown, or the database cannot be read. The key that
    /// confirms closes it, and the one that takes back does too. Basis: assumed, as with the flight plan.
    Fault(PlanFault),
}

/// The window as it is shown.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectWindow {
    /// Where its cursor stands.
    pub cursor: Cursor,
    /// The cursor is in the dark half of its flashing, as it is where something is being entered.
    pub is_dark: bool,
    /// The letters of the waypoint.
    pub search: Search,
    /// The waypoint.
    pub found: Option<Found>,
    /// The altitude at which it is crossed.
    pub crossing: Crossing,
    /// The way straight to it, or to the one that is highlighted among several.
    pub way: Placed<Ahead>,
    /// The course with which that arrives there, in whole degrees from the north of the display at the
    /// waypoint. It is flown while the crew has entered none.
    pub straight: Option<u16>,
    /// The course that the crew has entered.
    pub course: Option<CourseEntry>,
    /// The lists of waypoints, if they are open. The one that is highlighted there stands in the window.
    pub lists: Option<Submenu>,
    /// What stands over it.
    pub over: Option<Over>,
    /// Its menu, if that is open.
    pub menu: Option<Menu>,
}

/// Where the waypoint of the window is from, on which depends whether it is looked for again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Origin {
    /// It is being entered, and others can have the same identifier.
    Entered,
    /// The crew has chosen this one, here or on a page.
    Chosen,
    /// The crew has pointed there on a map, where there is no waypoint.
    Pointed,
    /// The end of this leg of the plan, or where the aircraft is flying to outside of it.
    Plan(Option<LegId>),
}

/// What is remembered of the window of one display while it is open.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct DirectTo {
    cursor: Cursor,
    search: Search,
    found: Option<Found>,
    origin: Origin,
    crossing: crossing::Own,
    course: Option<CourseEntry>,
    lists: Option<Lists>,
    over: Option<Over>,
    menu: Option<Options>,
}

impl Around<'_> {
    /// The course of the great circle to the waypoint, as the window shows it.
    fn course_to(&self, found: Option<&Found>) -> Option<u16> {
        let there = found?.waypoint.at;
        self.plan.course_into(there, self.here.at?, self.north)
    }
}

impl DirectTo {
    /// It opens with the end of this `leg`, at which the cursor of the plan stands, or else with the waypoint of
    /// a `page`, or else with the one that is flown to. Without any of them its field is empty.
    pub(crate) fn open(
        leg: Option<LegId>,
        page: Option<Waypoint>,
        plan: &FlightPlan,
        database: &dyn NavDb,
    ) -> Self {
        let of_the_plan = |to: Destination| {
            let waypoint = Waypoint::of_the_database(&to.point, database);
            (waypoint, Origin::Plan(to.leg))
        };
        let start = leg
            .and_then(|leg| plan.end_of(leg))
            .map(of_the_plan)
            .or_else(|| page.map(|page| (page, Origin::Chosen)))
            .or_else(|| plan.flown_to().map(of_the_plan));
        let (waypoint, origin) = start.unzip();
        let origin = origin.unwrap_or(Origin::Entered);
        Self {
            cursor: Cursor::Waypoint,
            search: Search::whole(waypoint.map(|waypoint| waypoint.ident)),
            found: waypoint.map(Found::alone),
            origin,
            crossing: crossing::Own::default(),
            course: None,
            lists: None,
            over: None,
            menu: None,
        }
    }

    /// Does what this hand does in the window. Another one than those of the knob for the pages and of the keys
    /// beside it does nothing here.
    pub(crate) fn work(&mut self, act: Act, around: &mut Around<'_>) -> DirectOutcome {
        match act {
            Act::LargeFms(clicks) => {
                self.large(clicks, around);
                DirectOutcome::Stay
            }
            Act::SmallFms(clicks) => {
                self.small(clicks, around);
                DirectOutcome::Stay
            }
            Act::Enter => self.enter(around),
            Act::Clear => {
                if self.clear() {
                    DirectOutcome::Stay
                } else {
                    DirectOutcome::Close
                }
            }
            // One that is open stays as it is, and what stands over the window goes. Basis: assumed.
            Act::Menu => {
                (self.over, self.lists) = (None, None);
                self.menu = self.menu.or(Some(Options::default()));
                DirectOutcome::Stay
            }
            // Without a menu there is always a cursor, which does not go. Basis: assumed, as on the flight
            // display with its other windows.
            Act::PushFms => {
                self.menu = None;
                DirectOutcome::Stay
            }
            _ => DirectOutcome::Stay,
        }
    }

    /// The window with the aircraft where `ground` has it, with its courses from this `north`.
    pub(crate) fn shown(
        &self,
        plan: &FlightPlan,
        ground: &Placed<Whereabouts>,
        north: North,
        is_dark: bool,
    ) -> DirectWindow {
        let ground = ground.map(|ground| ground.seen_from(north));
        let listed = self
            .lists
            .as_ref()
            .and_then(|lists| lists.chosen().copied());
        let to = match &self.over {
            Some(Over::Duplicates(all)) => all.chosen().copied(),
            _ => listed.or(self.found.map(|found| found.waypoint)),
        };
        let straight = |ground: &Whereabouts, to: LatLon| {
            Ahead::straight(to, ground.here(), ground.east.valid())
        };
        let way = |ground: &Whereabouts| to.map(|to| straight(ground, to.at));
        let course = || plan.course_into(to?.at, ground.either().at?, north);
        DirectWindow {
            cursor: self.cursor,
            is_dark: is_dark && self.is_entering(),
            search: listed.map_or(self.search, |listed| Search::whole(Some(listed.ident))),
            found: listed.map(Found::alone).or(self.found),
            way: ground.as_ref().map(way).transpose().unwrap_or_default(),
            straight: course(),
            // What was entered belongs to the waypoint that the window had before.
            crossing: match listed {
                Some(_) => Crossing::default(),
                None => self.crossing(plan),
            },
            course: self.course.filter(|_| listed.is_none()),
            lists: self.lists.map(|lists| lists.shown),
            over: self.over,
            menu: self.options(plan),
        }
    }
}

impl DirectTo {
    fn is_entering(&self) -> bool {
        if self.lists.is_some() {
            return false;
        }
        match self.cursor {
            Cursor::Waypoint => !self.search.is_whole(),
            Cursor::Altitude | Cursor::Before => self.crossing.entry.is_some(),
            Cursor::Course => self.course.is_some(),
            Cursor::Activate | Cursor::Hold => false,
        }
    }

    /// Turns the large ring: to another letter, figure or field, and not beyond the first and the last. Among
    /// several waypoints it highlights another one. True, as with the other hands: the window stays open.
    fn large(&mut self, clicks: i8, around: &Around<'_>) -> bool {
        if let Some(lists) = &mut self.lists {
            lists.large(clicks, around);
        } else if self.choose(clicks, around) {
            // Something stands over the window.
        } else if let Some(entry) = &mut self.crossing.entry {
            entry.go(clicks);
        } else {
            for _ in 0..clicks.unsigned_abs() {
                if clicks > 0 {
                    self.go_on();
                } else {
                    self.go_back();
                }
            }
        }
        true
    }

    fn go_on(&mut self) {
        match self.cursor {
            Cursor::Waypoint => {
                if !self.search.go_on(self.found.as_ref()) {
                    self.cursor = Cursor::Altitude;
                }
            }
            Cursor::Altitude => self.cursor = Cursor::Before,
            Cursor::Before => self.cursor = Cursor::Course,
            Cursor::Course => {
                if !self.course.as_mut().is_some_and(CourseEntry::go_on) {
                    self.keep_course();
                    self.cursor = Cursor::Activate;
                }
            }
            Cursor::Activate => self.cursor = Cursor::Hold,
            Cursor::Hold => {}
        }
    }

    fn go_back(&mut self) {
        match self.cursor {
            Cursor::Waypoint => self.search.go_back(),
            Cursor::Altitude => {
                self.search.go_to_last();
                self.cursor = Cursor::Waypoint;
            }
            Cursor::Before => self.cursor = Cursor::Altitude,
            Cursor::Course => {
                if !self.course.as_mut().is_some_and(CourseEntry::go_back) {
                    self.keep_course();
                    self.cursor = Cursor::Before;
                }
            }
            Cursor::Activate => self.cursor = Cursor::Course,
            Cursor::Hold => self.cursor = Cursor::Activate,
        }
    }

    /// Figures that are no course are given up as the cursor leaves them. Basis: assumed.
    fn keep_course(&mut self) {
        self.course = self.course.filter(|course| course.degrees().is_some());
    }

    /// Turns the small ring: it chooses the letter or the figure at the cursor.
    fn small(&mut self, clicks: i8, around: &Around<'_>) -> bool {
        if let Some(lists) = &mut self.lists {
            lists.small(clicks, around);
            return true;
        }
        if clicks == 0 || self.choose(clicks, around) {
            return true;
        }
        match self.cursor {
            Cursor::Waypoint if clicks < 0 && self.search.is_blank() => {
                self.lists = Some(Lists::open(around));
            }
            Cursor::Waypoint => self.enter_letter(clicks, around.index()),
            Cursor::Altitude | Cursor::Before => self.turn_crossing(clicks, around.plan),
            Cursor::Course => {
                let shown = around.course_to(self.found.as_ref());
                let entry = self.course.get_or_insert(CourseEntry::of(shown));
                entry.turn(clicks);
            }
            Cursor::Activate | Cursor::Hold => {}
        }
        true
    }

    /// The first click opens an empty entry, as in the flight plan.
    fn enter_letter(&mut self, clicks: i8, index: Index<'_>) {
        let mut left = clicks;
        if self.search.is_whole() && self.search.field == Field::Ident {
            self.search = Search::of(Entry::of(None));
            left = clicks.saturating_sub(1);
        }
        self.found = self.search.turn(left, index);
        self.origin = if self.search.is_by_ident() {
            Origin::Entered
        } else {
            Origin::Chosen
        };
        self.forget();
    }

    /// Another waypoint has another course and another altitude: what was entered for the last one goes, which is
    /// assumed.
    fn forget(&mut self) {
        self.course = None;
        self.crossing = crossing::Own::default();
    }

    /// Highlights another option of the menu, or another waypoint of one name. While something is said nothing else
    /// turns either. False: there is none of them.
    fn choose(&mut self, clicks: i8, around: &Around<'_>) -> bool {
        if self.menu.is_some() {
            self.turn_options(clicks, around.plan);
            return true;
        }
        match &mut self.over {
            Some(Over::Duplicates(all)) => {
                // The last one may have been deleted on the other display. Then the old list stays until it is
                // confirmed, where it is looked for again.
                *all = around.index().turned(all, clicks).unwrap_or(*all);
                true
            }
            Some(Over::Fault(_)) => true,
            None => false,
        }
    }

    /// Takes back: what stands over the window closes, or the entry of the altitude or of the distance, and otherwise
    /// the window. False: that.
    fn clear(&mut self) -> bool {
        self.menu.take().is_some()
            || self.lists.take().is_some()
            || self.over.take().is_some()
            || self.crossing.entry.take().is_some()
    }
}
