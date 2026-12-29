// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the unit of the multi-function display knows and remembers, step by step.
//!
//! Not here yet: the page with which it starts, what stands on the other pages, the options of the menu of
//! the map, and what is said for the unit of the flight display. A page without contents has its title.

use core::time::Duration;

use avionics_base::navdata::EmptyNavDb;
use avionics_base::readings::Readings;
use avionics_base::time::Time;

use crate::catalogue_page::{self, CATALOGUE};
use crate::data_bar::Sources;
use crate::deck::{DeckError, Given};
use crate::direct_to::DirectTo;
use crate::engine_strip::{Counted, StripPage, is_dark};
use crate::flight_plan::Navigation;
use crate::leaning::Leaning;
use crate::load_frequency::{LoadWindow, Place};
use crate::multi_function_display::MultiFunctionDisplay;
use crate::nearest_page;
use crate::pages::{Group, Title};
use crate::plan_list::PlanList;
use crate::plan_view::PlanView;
use crate::plan_work::{ACTIVATE, ACTIVE_PLAN, PlanOption, PlanWork};
use crate::setup_page::{self, Moment, Part};
use crate::softkeys::levels::{KeyState, Levels};
use crate::softkeys::{Display, Key, Kind, TOP};
use crate::stored_plans::StoredPlans;
use crate::system_page;
use crate::totalizer::Entry;
use crate::tuning::Tuning;
use crate::unit::Act;
use crate::user_page::Work;
use crate::utility::{Cursor, Utility, UtilityPage};
use crate::waypoint_page;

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

/// The key that asks whether to set the page back.
const DEFAULTS_KEY: &str = "Defaults";

/// The key that asks whether to fly the leg at the cursor.
const ACTIVATE_KEY: &str = "ACT Leg";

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
    /// What it does on those with a waypoint of the database.
    waypoints: waypoint_page::Work,
    /// What it does on those with the nearest waypoints.
    nearest: nearest_page::Work,
    /// What it does on those on which the system is set up.
    setup: setup_page::Work,
    /// What it does on that with the state of the system.
    system: system_page::Work,
    /// What it does with the flight plan.
    plan: PlanWork,
    /// How its page shows the plan.
    view: PlanView,
    /// What it does on the page with the stored ones.
    catalogue: catalogue_page::Work,
    /// The window for a direct course, over whichever page is open.
    direct: DirectTo,
    /// The frequency that the crew has just loaded, and into which field, until the deck takes it.
    loaded: Option<(LoadWindow, Place)>,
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
            waypoints: waypoint_page::Work::default(),
            nearest: nearest_page::Work::default(),
            setup: setup_page::Work::default(),
            system: system_page::Work::default(),
            plan: PlanWork::default(),
            view: PlanView::default(),
            catalogue: catalogue_page::Work::default(),
            direct: DirectTo::default(),
            loaded: None,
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
    /// There is no database here: the [deck](crate::deck::Deck::step) is given one for both displays.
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
        let given = Given {
            now,
            readings,
            database: &EmptyNavDb,
        };
        for act in acts {
            went = went.and(self.work_one(act, given, counted, None));
        }
        self.finish_step(now, readings, counted, went)
    }

    pub(crate) fn begin_step(&mut self, now: Time) -> Result<(), DeckError> {
        self.system.begin_step();
        let mut went = self.begin(now);
        went = went.and(self.levels.advance(now).map_err(DeckError::from));
        self.close_window(now);
        went
    }

    pub(crate) fn work_one(
        &mut self,
        act: Act,
        given: Given<'_>,
        counted: &mut Counted,
        mut stored: Option<&mut StoredPlans>,
    ) -> Result<(), DeckError> {
        let now = given.now;
        let north = counted.setup.units.north;
        // The act before may have opened the page.
        self.waypoints
            .follow(self.shown.title, given, &counted.plan, north);
        self.nearest.follow(self.shown.title, given, counted);
        self.system.follow(given);
        if !self.plan.is_working() {
            // On the page with a stored plan it goes by the changes of that one.
            self.plan.notice(&counted.plan);
        }
        if self.work_load(act, now) || self.work_direct(act, given, counted, stored.as_deref_mut())
        {
            return Ok(());
        }
        let is_done = self.work_catalogue(act, given, counted, stored.as_deref_mut())?;
        let went = if is_done {
            Ok(())
        } else {
            self.work_page(act, given, counted, stored.as_deref_mut())
        };
        went.and(self.open_stored(now, counted, stored))
    }

    /// Does on any page what the hand does there.
    fn work_page(
        &mut self,
        act: Act,
        given: Given<'_>,
        counted: &mut Counted,
        stored: Option<&mut StoredPlans>,
    ) -> Result<(), DeckError> {
        let Given { now, readings, .. } = given;
        match act {
            Act::Softkey(slot) => self.press(slot, now, counted),
            Act::LargeFms(clicks) => self.turn_large(clicks, given, counted),
            Act::SmallFms(clicks) => self.turn_small(clicks, given, counted),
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
                self.enter(given, counted);
                self.store_plan(counted, stored);
                Ok(())
            }
            Act::FlightPlan => self.turn_plan(now),
            // The unit of the flight display takes the one, and the deck the other.
            Act::AltimeterSetting(_) | Act::Radios(_) | Act::DirectTo => Ok(()),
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
        let gauges = self.shown.engine.read(now, readings, counted);
        self.leaning.follow(&mut self.shown.engine);
        let sources = Sources {
            now,
            readings,
            counted,
            engine: &self.shown.engine,
        };
        self.shown.data = sources.bar();
        went = went.and(gauges.map_err(DeckError::from));
        self.shown.utility = self.utility(now, &counted.utility);
        let user = || self.user.page(&counted.points, is_dark(now));
        self.shown.user = (self.shown.page == USER_POINTS).then(user);
        self.shown.units = counted.setup.units;
        self.shown.setup = Part::titled(self.shown.title).map(|part| {
            let moment = Moment::of(now, readings, counted);
            self.setup.page(part, &counted.setup, moment, is_dark(now))
        });
        let names = self.turned.map(|_| self.names()).transpose();
        self.shown.window = names.unwrap_or_default();
        let row = self
            .levels
            .row(|key| self.state(key, counted.plan.navigation()));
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
        let navigation = counted.plan.navigation();
        let mut levels = self.levels;
        let pressed = levels.press(slot, now, |key| self.state(key, navigation));
        self.levels = levels;
        let Some(key) = pressed? else {
            return Ok(());
        };
        self.nearest.go_to(key.label);
        self.system.work(key.label);
        self.view.press(key.label);
        if self.is_catalogue() && self.catalogue.choose(key.label, false) {
            self.shown.menu = None;
            self.plan.drop_unconfirmed();
        }
        match key.label {
            NEXT_CYLINDER => self.leaning.select_next(self.shown.engine.selected),
            ASSISTANCE => self.leaning.turn_assistance(),
            DEFAULTS_KEY => self.setup.ask(),
            NEW_POINT if self.is_stored() && self.is_catalogue() => {
                self.shown.menu = None;
                self.catalogue.drop_unconfirmed();
                self.plan.begin();
            }
            ACTIVATE_KEY => {
                if let Some(option) = self.activation(counted.plan.navigation()) {
                    self.shown.menu = None;
                    self.plan.ask(option);
                }
            }
            _ => {}
        }
        if let Some(title) = Part::title_of(key.label) {
            self.open(self.titled(title)?, now)?;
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

    /// What the key for a leg asks: whether to fly the one at the cursor. None where the plan does not allow that.
    fn activation(&self, navigation: &Navigation) -> Option<PlanOption> {
        let is_free = self.shown.page == ACTIVE_PLAN && !self.direct.is_open();
        let spot = self.plan.spot(navigation).filter(|_| is_free);
        PlanOption::of(ACTIVATE, spot).filter(|option| option.is_available(navigation, false))
    }

    /// Whether the softkeys are for the page with the stored plans. None of them does what needs the aircraft on
    /// the ground.
    fn is_catalogue(&self) -> bool {
        self.shown.page == CATALOGUE && !self.direct.is_open()
    }

    /// How a key stands while the plan is flown like this.
    fn state(&self, key: &Key<'_>, navigation: &Navigation) -> KeyState {
        let assisting = self.leaning.is_assisting();
        match (key.label, key.kind) {
            _ if key.needs.is_some_and(|option| !is_installed(option)) => KeyState::Missing,
            (CHARTS_KEY, _) => KeyState::Unavailable,
            (_, Kind::Level(_)) => KeyState::Ready,
            (label, _) if Entry::of(label).is_some() => KeyState::Ready,
            (NEXT_CYLINDER, _) if !assisting && !self.shown.engine.is_alarming => KeyState::Ready,
            (ASSISTANCE, _) if assisting => KeyState::On,
            (ASSISTANCE | DEFAULTS_KEY, _) => KeyState::Ready,
            (label, _) if self.nearest.offers(label) => KeyState::Ready,
            (label, _) if self.system.hides(label) => KeyState::Missing,
            (label, _) if self.system.has(label) == Some(true) => KeyState::On,
            (label, _) if self.system.has(label).is_some() => KeyState::Ready,
            (label, _) if self.view.has(label) == Some(true) => KeyState::On,
            (label, _) if self.view.has(label).is_some() => KeyState::Ready,
            (NEW_POINT, _) if self.is_stored() && self.is_catalogue() => KeyState::Ready,
            (label, _) if self.is_catalogue() && self.catalogue.offers(label, false) => {
                KeyState::Ready
            }
            (ACTIVATE_KEY, _) if self.activation(navigation).is_some() => KeyState::Ready,
            (label, _) if Part::title_of(label) == Some(self.shown.title) => KeyState::On,
            (label, _) if Part::title_of(label).is_some() => KeyState::Ready,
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
        self.shown.load = None;
        self.direct.close();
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

    /// Shows the flight plan of the deck, or what the database has on a waypoint, if a page for that is open.
    pub(crate) fn show_plan(&mut self, given: Given<'_>, counted: &Counted) {
        let Given { now, readings, .. } = given;
        let north = counted.setup.units.north;
        self.waypoints
            .follow(self.shown.title, given, &counted.plan, north);
        self.shown.waypoint = self.waypoints.page(given, &counted.plan, north);
        self.nearest.follow(self.shown.title, given, counted);
        self.shown.nearest = self.nearest.page(now);
        self.system.follow(given);
        self.shown.system = self.system.page(given, counted.faults);
        // The other page with a plan is shown with the memory from which that comes.
        if !self.is_stored() {
            // The menu closes too, or it would stand over the window. Basis: assumed.
            if self.plan.notice(&counted.plan) {
                self.shown.menu = None;
            }
            self.plan.renew(given.index(&counted.points, &counted.plan));
            let list = || PlanList::now((&counted.plan, counted), readings, now, &self.plan);
            self.shown.plan = (self.shown.page == ACTIVE_PLAN).then(list);
        }
        let sources = Sources {
            now,
            readings,
            counted,
            engine: &self.shown.engine,
        };
        let list = self.shown.plan.as_mut();
        let list = list.filter(|_| self.shown.page == ACTIVE_PLAN);
        self.shown.plan_columns = list.and_then(|list| self.view.show(list, &sources));
        let ground = counted.plan.whereabouts(now, readings);
        let direct = &self.direct;
        self.shown.direct = direct.window(&counted.plan, &ground, north, is_dark(now));
    }

    /// Whether the crew has asked for the tone of the alerts in the last step.
    pub(crate) fn tests_tone(&self) -> bool {
        self.system.sounds()
    }

    /// What stands on the page with the timers, if it is open.
    fn utility(&self, now: Time, utility: &Utility) -> Option<UtilityPage> {
        let is_dark = is_dark(now);
        let cursor = self.cursor.map(|cursor| Cursor { is_dark, ..cursor });
        (self.shown.page == UTILITY).then(|| utility.page(cursor))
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

mod catalogue;
mod hands;
mod paging;
mod stored_page;
#[cfg(test)]
mod tests;

use stored_page::NEW_POINT;
