// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window in which the crew chooses a waypoint to fly to direct. Both displays have one, and each its own.
//!
//! Not here yet: the altitude there and the distance before it, a hold there, the lists that the knob opens the
//! other way round, and the map around the waypoint. Their fields are empty and the cursor passes over them.

use avionics_base::earth::LatLon;
use avionics_base::navdata::NavDb;
use avionics_plan::{Here, LegId};

use crate::dead_reckoning::Placed;
use crate::deck::Given;
use crate::engine_strip::Counted;
use crate::flight_plan::reckoned::Whereabouts;
use crate::flight_plan::{Destination, FlightPlan};
use crate::menu::{Menu, MenuOption};
use crate::navigation_status::Ahead;
use crate::plan_work::PlanFault;
use crate::setup::North;
use crate::unit::Act;
use crate::user_page::Entry;
use crate::user_points::UserPoints;
use crate::waypoint::{Duplicates, Field, Found, Index, Search, Waypoint};

mod confirmed;
mod course;

pub use course::CourseEntry;

/// What its menu offers.
pub const CANCEL: &str = "Cancel Direct-To NAV";

/// Where the cursor of the window stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Cursor {
    /// In a field of the waypoint, which its search tells.
    #[default]
    Waypoint,
    /// On the course.
    Course,
    /// On the button that begins to fly there.
    Activate,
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
    /// The way straight to it, or to the one that is highlighted among several.
    pub way: Placed<Ahead>,
    /// The course with which that arrives there, in whole degrees from the north of the display at the
    /// waypoint. It is flown while the crew has entered none.
    pub straight: Option<u16>,
    /// The course that the crew has entered.
    pub course: Option<CourseEntry>,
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
    /// The end of this leg of the plan, or where the aircraft is flying to outside of it.
    Plan(Option<LegId>),
}

/// What is remembered of the window while it is open.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Open {
    cursor: Cursor,
    search: Search,
    found: Option<Found>,
    origin: Origin,
    course: Option<CourseEntry>,
    over: Option<Over>,
    has_menu: bool,
}

/// The window of one display, open or not.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct DirectTo(Option<Open>);

/// What the hands in the window work with.
pub(crate) struct Around<'a> {
    pub(crate) points: &'a mut UserPoints,
    pub(crate) plan: &'a mut FlightPlan,
    pub(crate) database: &'a dyn NavDb,
    pub(crate) here: Here,
    /// From which the display counts its courses, and the crew those that are entered.
    pub(crate) north: North,
}

impl<'a> Around<'a> {
    /// What a deck has for the hands of this step.
    pub(crate) fn of(given: Given<'a>, counted: &'a mut Counted) -> Self {
        let ground = counted.plan.whereabouts(given.now, given.readings);
        let ground = ground.either();
        Self {
            points: &mut counted.points,
            plan: &mut counted.plan,
            database: given.database,
            here: ground.here(),
            north: counted.setup.units.north,
        }
    }

    fn index(&self) -> Index<'_> {
        Index::new(self.points, self.database, self.here.at)
    }

    /// The course of the great circle to the waypoint, as the window shows it.
    fn course_to(&self, found: Option<&Found>) -> Option<u16> {
        let there = found?.waypoint.at;
        self.plan.course_into(there, self.here.at?, self.north)
    }
}

impl DirectTo {
    /// Opens it with the end of this `leg`, at which the cursor of the plan stands, or else with the waypoint of
    /// a `page`, or else with the one that is flown to. Without any of them its field is empty.
    pub(crate) fn open(
        &mut self,
        leg: Option<LegId>,
        page: Option<Waypoint>,
        plan: &FlightPlan,
        database: &dyn NavDb,
    ) {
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
        self.0 = Some(Open {
            cursor: Cursor::Waypoint,
            search: Search::whole(waypoint.map(|waypoint| waypoint.ident)),
            found: waypoint.map(alone),
            origin: origin.unwrap_or(Origin::Entered),
            course: None,
            over: None,
            has_menu: false,
        });
    }

    pub(crate) const fn close(&mut self) {
        self.0 = None;
    }

    pub(crate) const fn is_open(&self) -> bool {
        self.0.is_some()
    }

    /// Does what this hand does in the window. Another one than those of the knob for the pages and of the keys
    /// beside it does nothing here.
    pub(crate) fn work(&mut self, act: Act, around: &mut Around<'_>) {
        let Some(open) = &mut self.0 else {
            return;
        };
        let stays = match act {
            Act::LargeFms(clicks) => open.large(clicks, around.index()),
            Act::SmallFms(clicks) => open.small(clicks, around),
            Act::Enter => open.enter(around),
            Act::Clear => open.clear(),
            // One that is open stays as it is, and what stands over the window goes. Basis: assumed.
            Act::Menu => {
                open.over = None;
                open.has_menu = true;
                true
            }
            // Without a menu there is always a cursor, which does not go. Basis: assumed, as on the flight
            // display with its other windows.
            Act::PushFms => {
                open.has_menu = false;
                true
            }
            _ => true,
        };
        if !stays {
            self.close();
        }
    }

    /// The window with the aircraft where `ground` has it, with its courses from this `north`.
    pub(crate) fn window(
        &self,
        plan: &FlightPlan,
        ground: &Placed<Whereabouts>,
        north: North,
        is_dark: bool,
    ) -> Option<DirectWindow> {
        let open = self.0.as_ref()?;
        let ground = ground.map(|ground| ground.seen_from(north));
        let to = match &open.over {
            Some(Over::Duplicates(all)) => all.chosen().copied(),
            _ => open.found.map(|found| found.waypoint),
        };
        let straight = |ground: &Whereabouts, to: LatLon| {
            Ahead::straight(to, ground.here(), ground.east.valid())
        };
        let way = |ground: &Whereabouts| to.map(|to| straight(ground, to.at));
        let course = || plan.course_into(to?.at, ground.either().at?, north);
        let menu = open.has_menu.then(|| {
            let option = MenuOption {
                label: CANCEL,
                is_available: plan.is_direct(),
            };
            Menu::new([option], plan.is_direct().then_some(0))
        });
        Some(DirectWindow {
            cursor: open.cursor,
            is_dark: is_dark && open.is_entering(),
            search: open.search,
            found: open.found,
            way: ground.as_ref().map(way).transpose().unwrap_or_default(),
            straight: course(),
            course: open.course,
            over: open.over,
            menu,
        })
    }
}

impl Open {
    fn is_entering(&self) -> bool {
        match self.cursor {
            Cursor::Waypoint => !self.search.is_whole(),
            Cursor::Course => self.course.is_some(),
            Cursor::Activate => false,
        }
    }

    /// Turns the large ring: to another letter, figure or field, and not beyond the first and the last. Among
    /// several waypoints it highlights another one. True, as with the other hands: the window stays open.
    fn large(&mut self, clicks: i8, index: Index<'_>) -> bool {
        if !self.choose(clicks, index) {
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
                    self.cursor = Cursor::Course;
                }
            }
            Cursor::Course => {
                if !self.course.as_mut().is_some_and(CourseEntry::go_on) {
                    self.keep_course();
                    self.cursor = Cursor::Activate;
                }
            }
            Cursor::Activate => {}
        }
    }

    fn go_back(&mut self) {
        match self.cursor {
            Cursor::Waypoint => self.search.go_back(),
            Cursor::Course => {
                if !self.course.as_mut().is_some_and(CourseEntry::go_back) {
                    self.keep_course();
                    self.search.go_to_last();
                    self.cursor = Cursor::Waypoint;
                }
            }
            Cursor::Activate => self.cursor = Cursor::Course,
        }
    }

    /// Figures that are no course are given up as the cursor leaves them. Basis: assumed.
    fn keep_course(&mut self) {
        self.course = self.course.filter(|course| course.degrees().is_some());
    }

    /// Turns the small ring: it chooses the letter or the figure at the cursor.
    fn small(&mut self, clicks: i8, around: &Around<'_>) -> bool {
        if clicks == 0 || self.choose(clicks, around.index()) {
            return true;
        }
        match self.cursor {
            Cursor::Waypoint => self.enter_letter(clicks, around.index()),
            Cursor::Course => {
                let shown = around.course_to(self.found.as_ref());
                let entry = self.course.get_or_insert(CourseEntry::of(shown));
                entry.turn(clicks);
            }
            Cursor::Activate => {}
        }
        true
    }

    /// The first click to the right opens an empty entry, as in the flight plan, and to the left there is
    /// nothing yet. Another waypoint has another course: one that was entered for the last one goes, which is
    /// assumed.
    fn enter_letter(&mut self, clicks: i8, index: Index<'_>) {
        let mut left = clicks;
        if self.search.is_whole() && self.search.field == Field::Ident {
            if clicks < 0 {
                return;
            }
            self.search = Search::of(Entry::of(None));
            left = clicks.saturating_sub(1);
        }
        self.found = self.search.turn(left, index);
        self.origin = if self.search.is_by_ident() {
            Origin::Entered
        } else {
            Origin::Chosen
        };
        self.course = None;
    }

    /// Highlights another waypoint of one name. While a menu is open or something is said nothing else turns
    /// either. False: there is none of them.
    fn choose(&mut self, clicks: i8, index: Index<'_>) -> bool {
        match &mut self.over {
            _ if self.has_menu => true,
            Some(Over::Duplicates(all)) => {
                // The last one may have been deleted on the other display. Then the old list stays until it is
                // confirmed, where it is looked for again.
                *all = index.turned(all, clicks).unwrap_or(*all);
                true
            }
            Some(Over::Fault(_)) => true,
            None => false,
        }
    }

    /// Takes back: what stands over the window closes, and otherwise the window. False: that.
    fn clear(&mut self) -> bool {
        core::mem::take(&mut self.has_menu) || self.over.take().is_some()
    }
}

/// The one that is meant, whoever else is called so.
const fn alone(waypoint: Waypoint) -> Found {
    Found {
        waypoint,
        has_others: false,
    }
}
