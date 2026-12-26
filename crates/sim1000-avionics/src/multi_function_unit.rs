// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the unit of the multi-function display knows and remembers, step by step.
//!
//! Not here yet: the page with which it starts, what stands on the other pages, the options of the menu of
//! the map, and what is said for the unit of the flight display. A page without contents has its title.

use core::time::Duration;

use avionics_base::readings::Readings;
use avionics_base::time::Time;

use crate::deck::DeckError;
use crate::engine_strip::{Counted, StripPage, is_dark};
use crate::flight_plan::Navigation;
use crate::leaning::Leaning;
use crate::menu::Menu;
use crate::multi_function_display::{Datum, MultiFunctionDisplay, PageNames};
use crate::pages::{Group, PagesError, Title, pages};
use crate::plan_list::PlanList;
use crate::softkeys::levels::{KeyState, Levels};
use crate::softkeys::{Display, Key, Kind, TOP, page_with_keys};
use crate::totalizer::Entry;
use crate::tuning::Tuning;
use crate::unit::{Act, track};
use crate::user_page::{Work, here};
use crate::utility::{Cursor, Reset, Utility, UtilityPage};

/// How long the window of the page groups stays after the last click. The crew will choose from two to
/// ten seconds; 02177-03b#fig-1-14 shows this one.
pub const WINDOW_TIME: Duration = Duration::from_secs(3);

/// How long the key that takes back is held until the navigation map comes.
pub const HELD: Duration = Duration::from_secs(2);

/// The level of the softkeys for the engine.
const ENGINE_KEYS: &str = "Engine";

/// The page with the timers.
const UTILITY: &str = "Utility";

/// The page with the waypoints of the crew.
const USER_POINTS: &str = "User Waypoint Information";

/// The page with the active flight plan, the first of its group.
const ACTIVE_PLAN: &str = "Active Flight Plan";

/// The key that is there and dead without charts.
const CHARTS_KEY: &str = "Charts";

/// The keys for leaning.
const NEXT_CYLINDER: &str = "CYL SLCT";
const ASSISTANCE: &str = "Assist";

/// The unit of the multi-function display.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MultiFunctionUnit {
    shown: MultiFunctionDisplay,
    levels: Levels,
    leaning: Leaning,
    /// The last click of the knob, for as long as the window is open.
    turned: Option<Time>,
    /// Since when the key that takes back is held.
    clear_held: Option<Time>,
    /// The cursor, on a page that has fields.
    cursor: Option<Cursor>,
    /// What the crew does on the page with its waypoints.
    user: Work,
    /// The page from which the crew came to those of the flight plan.
    before_plan: Option<Title<'static>>,
}

impl MultiFunctionUnit {
    /// A unit that gets its power `now`. It has no page before its first step.
    #[must_use]
    pub fn new(now: Time) -> Self {
        Self {
            shown: MultiFunctionDisplay::default(),
            levels: Levels::new(Display::MultiFunction, "", now),
            leaning: Leaning::default(),
            turned: None,
            clear_held: None,
            cursor: None,
            user: Work::default(),
            before_plan: None,
        }
    }

    /// What its screen shows.
    #[must_use]
    pub const fn shown(&self) -> &MultiFunctionDisplay {
        &self.shown
    }

    /// Goes on to what the units say at `now`, after the crew has done `acts`, the first of them first.
    /// Softkeys change what is `counted`.
    ///
    /// There is an error only when a table in the build cannot be used. Everything else is up to date
    /// then too.
    pub fn step(
        &mut self,
        now: Time,
        readings: &Readings<'_>,
        counted: &mut Counted,
        acts: impl IntoIterator<Item = Act>,
    ) -> Result<(), DeckError> {
        let mut went = self.begin(now);
        went = went.and(self.levels.advance(now).map_err(DeckError::from));
        self.close_window(now);
        went = went.and(self.go_to_map(now));
        for act in acts {
            let done = match act {
                Act::Softkey(slot) => self.press(slot, now, counted),
                Act::LargeFms(clicks) => self.turn_large(clicks, now, counted),
                Act::SmallFms(clicks) => self.turn_small(clicks, now, counted),
                Act::Menu => self.open_menu(),
                Act::Clear => {
                    self.clear(now, counted);
                    Ok(())
                }
                Act::ClearReleased => {
                    self.let_go();
                    Ok(())
                }
                Act::PushFms => {
                    self.push();
                    Ok(())
                }
                Act::Enter => {
                    self.enter(now, readings, counted);
                    Ok(())
                }
                Act::FlightPlan => self.turn_plan(now),
                // The unit of the flight display takes the one, and the deck the other.
                Act::AltimeterSetting(_) | Act::Radios(_) => Ok(()),
                Act::SelectedHeading(_) | Act::PushHeading => Ok(()),
                Act::SelectedCourse(_) | Act::PushCourse => Ok(()),
                Act::LargeAltitude(_) | Act::SmallAltitude(_) => Ok(()),
            };
            went = went.and(done);
        }
        self.read(now, readings);
        let gauges = self.shown.engine.read(now, readings, counted);
        self.leaning.follow(&mut self.shown.engine);
        went = went.and(gauges.map_err(DeckError::from));
        self.shown.utility = self.utility(now, &counted.utility);
        let user = || self.user.page(&counted.points, is_dark(now));
        self.shown.user = (self.shown.page == USER_POINTS).then(user);
        let names = self.turned.map(|_| self.names()).transpose();
        self.shown.window = names.unwrap_or_default();
        let row = self.levels.row(|key| self.state(key));
        self.shown.softkeys = row.unwrap_or_default();
        went.and(names.map(|_| ()).map_err(DeckError::from))
            .and(row.map(|_| ()).map_err(DeckError::from))
    }

    /// Goes to the first page of all when there is none yet.
    fn begin(&mut self, now: Time) -> Result<(), DeckError> {
        if self.shown.page.is_empty() {
            self.open(self.first(Group::Map)?, now)?;
        }
        Ok(())
    }

    fn read(&mut self, now: Time, readings: &Readings<'_>) {
        let shown = &mut self.shown;
        let (track, ground_speed) = track(readings, now);
        for datum in &mut shown.data {
            match datum {
                Datum::GroundSpeed(speed) => *speed = ground_speed,
                Datum::Track(shown) => *shown = track,
                Datum::DesiredTrack(_) | Datum::TimeEnroute => {}
            }
        }
    }

    /// Shows what the radios are tuned to.
    pub(crate) fn tune(&mut self, tuning: &Tuning) {
        let shown = &mut self.shown;
        tuning.show(&mut shown.navigation_radios, &mut shown.com_radios);
    }

    fn press(&mut self, slot: u8, now: Time, counted: &mut Counted) -> Result<(), DeckError> {
        self.levels.advance(now)?;
        let before = self.levels.open();
        let mut levels = self.levels;
        let pressed = levels.press(slot, now, |key| self.state(key));
        self.levels = levels;
        let Some(key) = pressed? else {
            return Ok(());
        };
        match key.label {
            NEXT_CYLINDER => self.leaning.select_next(self.shown.engine.selected),
            ASSISTANCE => self.leaning.turn_assistance(),
            _ => {}
        }
        if let Some(entry) = Entry::of(key.label) {
            counted.fuel.enter(entry);
        }
        if let Kind::Level(to) = key.kind
            && let Some(page) = page_after(before, to)
        {
            self.shown.engine.page = page;
            self.leaning.turn_to(page);
        }
        Ok(())
    }

    /// How a key stands.
    fn state(&self, key: &Key<'_>) -> KeyState {
        let assisting = self.leaning.is_assisting();
        match (key.label, key.kind) {
            _ if key.needs.is_some_and(|option| !is_installed(option)) => KeyState::Missing,
            (CHARTS_KEY, _) => KeyState::Unavailable,
            (_, Kind::Level(_)) => KeyState::Ready,
            (label, _) if Entry::of(label).is_some() => KeyState::Ready,
            (NEXT_CYLINDER, _) if !assisting && !self.shown.engine.is_alarming => KeyState::Ready,
            (ASSISTANCE, _) if assisting => KeyState::On,
            (ASSISTANCE, _) => KeyState::Ready,
            _ => KeyState::Unavailable,
        }
    }

    /// Closes the window when its time is over. When the clock was set back the time begins anew.
    fn close_window(&mut self, now: Time) {
        self.turned = self
            .turned
            .map(|turned| turned.min(now))
            .filter(|turned| now.since(*turned).unwrap_or_default() < WINDOW_TIME);
    }

    /// Forgets that a key is held.
    pub(crate) const fn let_go(&mut self) {
        self.clear_held = None;
    }

    /// Shows the navigation map when the key that takes back was held for long enough.
    fn go_to_map(&mut self, now: Time) -> Result<(), DeckError> {
        let since = self.clear_held.and_then(|at| now.since(at));
        if since.is_none_or(|since| since < HELD) {
            return Ok(());
        }
        self.let_go();
        self.go_to_first(Group::Map, now)
    }

    /// Shows the first page of a group, over which no menu and no window stays open.
    fn go_to_first(&mut self, group: Group, now: Time) -> Result<(), DeckError> {
        self.shown.menu = None;
        self.turned = None;
        self.open(self.first(group)?, now)
    }

    /// Presses the key of the flight plan: its first page comes, and on a page of its group the one from
    /// which the crew came. The navigation map stands in for one that is not known, which is assumed.
    fn turn_plan(&mut self, now: Time) -> Result<(), DeckError> {
        if self.shown.group != Group::FlightPlan {
            return self.go_to_first(Group::FlightPlan, now);
        }
        self.go_to_first(Group::Map, now)?;
        self.open(self.before_plan, now)
    }

    /// Shows the flight plan of the deck, if its page is open.
    pub(crate) fn plan(&mut self, now: Time, readings: &Readings<'_>, navigation: &Navigation) {
        let list = || PlanList::now(navigation, readings, now);
        self.shown.plan = (self.shown.page == ACTIVE_PLAN).then(list);
    }

    /// Presses the key that takes back: a menu closes, and otherwise what is entered at the cursor goes.
    fn clear(&mut self, now: Time, counted: &Counted) {
        self.clear_held = Some(now);
        if self.shown.menu.take().is_some() {
            return;
        }
        if let Some(cursor) = &mut self.cursor {
            cursor.clear(&counted.utility);
        }
        self.user.clear(&counted.points);
    }

    /// Pushes the knob: a menu closes, and otherwise the cursor comes or goes, where there are fields.
    fn push(&mut self) {
        if self.shown.menu.take().is_some() {
            return;
        }
        if self.shown.page == USER_POINTS {
            self.user.push();
        }
        self.cursor = match self.cursor {
            None if self.shown.page == UTILITY => Some(Cursor::default()),
            _ => None,
        };
        self.turned = None;
    }

    /// Confirms: the option that is highlighted, whose menu closes, or what is entered at the cursor.
    fn enter(&mut self, now: Time, readings: &Readings<'_>, counted: &mut Counted) {
        if let Some(menu) = &self.shown.menu {
            if let Some(reset) = menu.chosen().and_then(Reset::of) {
                counted.utility.reset(reset, now);
                self.shown.menu = None;
            }
        } else if let Some(cursor) = &mut self.cursor {
            cursor.enter(&mut counted.utility);
        } else {
            self.user.enter(&mut counted.points, here(readings, now));
        }
    }

    fn turn_large(&mut self, clicks: i8, now: Time, counted: &Counted) -> Result<(), DeckError> {
        match &mut self.cursor {
            Some(cursor) if self.shown.menu.is_none() => {
                cursor.large(clicks, &counted.utility);
                Ok(())
            }
            _ if self.user.has_cursor() && self.shown.menu.is_none() => {
                self.user.large(clicks, &counted.points);
                Ok(())
            }
            _ => self.turn(clicks, now, Self::go_to_group),
        }
    }

    fn turn_small(&mut self, clicks: i8, now: Time, counted: &Counted) -> Result<(), DeckError> {
        match &mut self.cursor {
            Some(cursor) if self.shown.menu.is_none() => {
                cursor.small(clicks, &counted.utility);
                Ok(())
            }
            _ if self.user.has_cursor() && self.shown.menu.is_none() => {
                self.user.small(clicks);
                Ok(())
            }
            _ => self.turn(clicks, now, Self::go_to_page),
        }
    }

    /// What stands on the page with the timers, if it is open.
    fn utility(&self, now: Time, utility: &Utility) -> Option<UtilityPage> {
        let is_dark = is_dark(now);
        let cursor = self.cursor.map(|cursor| Cursor { is_dark, ..cursor });
        (self.shown.page == UTILITY).then(|| utility.page(cursor))
    }

    /// Opens the menu of the page. One that is open stays as it is.
    fn open_menu(&mut self) -> Result<(), DeckError> {
        if self.shown.menu.is_none() {
            let (group, page) = (self.shown.group.name(), self.shown.page);
            self.shown.menu = Some(Menu::of(group, page, |label| Reset::of(label).is_some())?);
            self.turned = None;
        }
        Ok(())
    }

    /// Turns the knob: in the menu when that is open, otherwise in the window of the page groups. The first
    /// click opens the window and does nothing else.
    fn turn(
        &mut self,
        clicks: i8,
        now: Time,
        go: impl FnOnce(&mut Self, i8, Time) -> Result<(), DeckError>,
    ) -> Result<(), DeckError> {
        if let Some(menu) = &mut self.shown.menu {
            menu.turn(clicks);
            return Ok(());
        }
        if clicks == 0 {
            return Ok(());
        }
        let opens = self.turned.replace(now).is_none();
        let left = if opens {
            clicks.saturating_sub(clicks.signum())
        } else {
            clicks
        };
        if left == 0 {
            return Ok(());
        }
        go(self, left, now)
    }

    /// Goes so many groups to the right, to the first page there. After the last group there is none.
    /// Basis: assumed; the original does not say what lies beyond the last one, nor which page of a group comes.
    fn go_to_group(&mut self, clicks: i8, now: Time) -> Result<(), DeckError> {
        let mut groups = Group::ALL.iter();
        let place = groups.position(|group| *group == self.shown.group);
        let last = Group::ALL.len().saturating_sub(1);
        let to = moved(place.unwrap_or_default(), clicks, last);
        match Group::ALL.get(to) {
            Some(group) if *group != self.shown.group => self.open(self.first(*group)?, now),
            _ => Ok(()),
        }
    }

    /// Goes so many pages down the list. After the last page there is none. Basis: assumed, as that of
    /// the groups.
    fn go_to_page(&mut self, clicks: i8, now: Time) -> Result<(), DeckError> {
        let mut place = 0;
        let mut last = 0;
        for (number, page) in pages(self.shown.group, is_installed)?.enumerate() {
            if page?.page == self.shown.page {
                place = number;
            }
            last = number;
        }
        let to = moved(place, clicks, last);
        match pages(self.shown.group, is_installed)?.nth(to) {
            Some(page) => self.open(Some(page?), now),
            None => Ok(()),
        }
    }

    /// The first page of a group.
    fn first(&self, group: Group) -> Result<Option<Title<'static>>, PagesError> {
        pages(group, is_installed)?.next().transpose()
    }

    /// Opens a page with the first level of its softkeys. The page that is open stays as it is.
    fn open(&mut self, page: Option<Title<'static>>, now: Time) -> Result<(), DeckError> {
        let Some(to) = page else {
            return Ok(());
        };
        if self.shown.page != to.page {
            self.cursor = None;
            self.user.leave();
        }
        if self.shown.group != Group::FlightPlan && to.group == Group::FlightPlan {
            self.before_plan = self.first_title(self.shown.group, self.shown.page)?;
        }
        self.shown.group = to.group;
        self.shown.page = to.page;
        self.shown.title = to.title;
        self.levels
            .turn_to(page_with_keys(to.group.name(), to.page)?, now);
        Ok(())
    }

    /// The first title of a page.
    fn first_title(&self, group: Group, page: &str) -> Result<Option<Title<'static>>, PagesError> {
        let is_it =
            |title: &Result<Title<'_>, _>| title.as_ref().map_or(true, |title| title.page == page);
        pages(group, is_installed)?.find(is_it).transpose()
    }

    /// The names of the pages of the group.
    fn names(&self) -> Result<PageNames, PagesError> {
        let mut names = PageNames::default();
        for (page, name) in pages(self.shown.group, is_installed)?.zip(&mut names) {
            *name = Some(page?.page);
        }
        Ok(names)
    }
}

/// The page of the strip after a key that opens the level `to`, and `before` which level was open. None
/// when the key has nothing to do with the strip.
fn page_after(before: &str, to: &str) -> Option<StripPage> {
    match (before, to) {
        (_, "Lean") => Some(StripPage::Lean),
        (_, "System" | "GAL REM") => Some(StripPage::System),
        // Back from the level of the engine, too.
        (_, ENGINE_KEYS) | (ENGINE_KEYS, TOP) => Some(StripPage::Engine),
        _ => None,
    }
}

/// `clicks` from `place`, but not beyond the first and the `last`.
fn moved(place: usize, clicks: i8, last: usize) -> usize {
    place.saturating_add_signed(isize::from(clicks)).min(last)
}

/// Nothing that is an option is installed yet.
const fn is_installed(_option: &str) -> bool {
    false
}

#[cfg(test)]
mod tests;
