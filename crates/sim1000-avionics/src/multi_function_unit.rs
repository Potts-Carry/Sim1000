// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the unit of the multi-function display knows and remembers, step by step.
//!
//! Not here yet: the page with which it starts, what stands on the other pages, the options of the menu of
//! the map, and what is said for the unit of the flight display. A page without contents has its title.

use core::time::Duration;

use avionics_base::readings::Readings;
use avionics_base::time::Time;
use avionics_plan::Here;

use crate::deck::DeckError;
use crate::engine_strip::{Counted, StripPage, is_dark};
use crate::leaning::Leaning;
use crate::menu::Menu;
use crate::multi_function_display::{Datum, MultiFunctionDisplay};
use crate::pages::{Group, Title};
use crate::plan_list::PlanList;
use crate::plan_work::{ACTIVE_PLAN, PlanOption, PlanWork};
use crate::softkeys::levels::{KeyState, Levels};
use crate::softkeys::{Display, Key, Kind, TOP};
use crate::totalizer::Entry;
use crate::tuning::Tuning;
use crate::unit::{Act, track};
use crate::user_page::{Work, here, is_on_ground};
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
    /// What it does with the flight plan.
    plan: PlanWork,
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
            plan: PlanWork::default(),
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
        let mut went = self.begin_step(now);
        for act in acts {
            went = went.and(self.work_one(act, now, readings, counted));
        }
        self.finish_step(now, readings, counted, went)
    }

    pub(crate) fn begin_step(&mut self, now: Time) -> Result<(), DeckError> {
        let mut went = self.begin(now);
        went = went.and(self.levels.advance(now).map_err(DeckError::from));
        self.close_window(now);
        went
    }

    pub(crate) fn work_one(
        &mut self,
        act: Act,
        now: Time,
        readings: &Readings<'_>,
        counted: &mut Counted,
    ) -> Result<(), DeckError> {
        match act {
            Act::Softkey(slot) => self.press(slot, now, counted),
            Act::LargeFms(clicks) => self.turn_large(clicks, now, counted),
            Act::SmallFms(clicks) => self.turn_small(clicks, now, counted),
            Act::Menu => self.open_menu(now, readings, counted),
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
            Act::SelectedHeading(_) | Act::PushHeading | Act::SelectHeading(_) => Ok(()),
            Act::SelectedCourse(_) | Act::PushCourse => Ok(()),
            Act::SelectAltimeter(_)
            | Act::SelectCourse { .. }
            | Act::LargeAltitude(_)
            | Act::SmallAltitude(_)
            | Act::SelectAltitude(_) => Ok(()),
        }
    }

    pub(crate) fn finish_step(
        &mut self,
        now: Time,
        readings: &Readings<'_>,
        counted: &mut Counted,
        mut went: Result<(), DeckError>,
    ) -> Result<(), DeckError> {
        went = went.and(self.go_to_map(now));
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
                // Those are of the plan.
                Datum::DesiredTrack(_) | Datum::TimeEnroute(_) => {}
            }
        }
    }

    /// Forgets what was measured in the flight before.
    pub(crate) fn new_flight(&mut self) {
        self.leaning.new_flight();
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
        // Time has closed the level with the key that ends the assistance, and its page is still there: the way
        // back to that key is not to end it.
        let is_way_back = self.leaning.is_assisting() && before == TOP;
        if let Kind::Level(to) = key.kind
            && let Some(page) = page_after(before, to).filter(|_| !is_way_back)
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
    pub(crate) fn show_plan(&mut self, now: Time, readings: &Readings<'_>, counted: &Counted) {
        // The menu closes too, or it would stand over the window. Basis: assumed.
        if self.plan.notice(&counted.plan) {
            self.shown.menu = None;
        }
        let list = || PlanList::now(counted, readings, now, &self.plan);
        self.shown.plan = (self.shown.page == ACTIVE_PLAN).then(list);
        data_bar::follow(&mut self.shown.data, now, readings, &counted.plan);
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
        self.plan.clear(counted.plan.navigation());
    }

    /// Pushes the knob: a menu closes, and otherwise the cursor comes or goes, where there are fields.
    fn push(&mut self) {
        if self.shown.menu.take().is_some() {
            return;
        }
        if self.shown.page == USER_POINTS {
            self.user.push();
        }
        if self.shown.page == ACTIVE_PLAN {
            self.plan.push();
        }
        self.cursor = match self.cursor {
            None if self.shown.page == UTILITY => Some(Cursor::default()),
            _ => None,
        };
        self.turned = None;
    }

    /// Confirms: the option that is highlighted, whose menu closes, or what is entered at the cursor.
    fn enter(&mut self, now: Time, readings: &Readings<'_>, counted: &mut Counted) {
        let (at, on_ground) = (here(readings, now), is_on_ground(readings, now));
        if let Some(menu) = &self.shown.menu {
            let chosen = menu.chosen();
            if self.shown.page == USER_POINTS {
                let offer = |label| self.user.offers(label, &counted.points, on_ground);
                if let Some(offer) = chosen.and_then(offer) {
                    self.user.take(offer);
                    self.shown.menu = None;
                }
                return;
            }
            if let Some(reset) = chosen.and_then(Reset::of) {
                counted.utility.reset(reset, now);
                self.shown.menu = None;
            }
            let spot = self.plan.spot(counted.plan.navigation());
            if let Some(option) = chosen.and_then(|label| PlanOption::of(label, spot)) {
                self.plan.ask(option);
                self.shown.menu = None;
            }
        } else if let Some(cursor) = &mut self.cursor {
            cursor.enter(&mut counted.utility);
        } else if self.plan.is_working() {
            self.plan
                .enter(&mut counted.points, &mut counted.plan, Here { at });
        } else {
            self.user.enter(&mut counted.points, at, on_ground);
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
            _ if self.plan.is_working() && self.shown.menu.is_none() => {
                self.plan.large(clicks, counted.plan.navigation());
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
            _ if self.plan.is_working() && self.shown.menu.is_none() => {
                self.plan.small(clicks, counted.plan.navigation());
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
    fn open_menu(
        &mut self,
        now: Time,
        readings: &Readings<'_>,
        counted: &Counted,
    ) -> Result<(), DeckError> {
        if self.shown.menu.is_none() {
            let (group, page) = (self.shown.group.name(), self.shown.page);
            let navigation = counted.plan.navigation();
            let spot = self.plan.spot(navigation);
            let on_ground = is_on_ground(readings, now);
            let is_available = |label: &str| {
                if page == USER_POINTS {
                    return self
                        .user
                        .offers(label, &counted.points, on_ground)
                        .is_some();
                }
                let option = PlanOption::of(label, spot);
                Reset::of(label).is_some()
                    || option.is_some_and(|option| option.is_available(navigation))
            };
            self.shown.menu = Some(Menu::of(group, page, is_available)?);
            self.plan.drop_unconfirmed();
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

/// Nothing that is an option is installed yet.
const fn is_installed(_option: &str) -> bool {
    false
}

mod data_bar;
mod paging;
#[cfg(test)]
mod tests;
