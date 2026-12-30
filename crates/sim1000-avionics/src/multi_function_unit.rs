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

use crate::catalogue_page;
use crate::checklist_page;
use crate::data_bar::Sources;
use crate::deck::{DeckError, Given, Lent};
use crate::engine_strip::{Counted, is_dark};
use crate::gps_page;
use crate::key_window::KeyWork;
use crate::load_frequency::{LoadWindow, Place};
use crate::map::settings;
use crate::multi_function_display::MultiFunctionDisplay;
use crate::nearest_page;
use crate::pages::{Group, Title};
use crate::plan_list::PlanList;
use crate::plan_view::{AroundPlan, PlanView};
use crate::plan_work::{ACTIVE_PLAN, PlanWork};
use crate::setup::profiles::ProfileCard;
use crate::setup::{Intensity, PageNavigation};
use crate::setup_page::{self, Moment, Part, Settings, SetupPage};
use crate::softkeys::Display;
use crate::softkeys::levels::Levels;
use crate::system_page;
use crate::trip_page;
use crate::tuning::Tuning;
use crate::unit::Act;
use crate::user_page::Work;
use crate::utility::{Cursor, Utility, UtilityPage};
use crate::vertical_navigation::{ProfileField, VerticalProfile};
use crate::waypoint_page;

/// How long the key that takes back is held until the navigation map comes.
pub const HELD: Duration = Duration::from_secs(2);

/// The page with the timers.
const UTILITY: &str = "Utility";

/// The page with the waypoints of the crew.
const USER_POINTS: &str = "User Waypoint Information";

/// The unit of the multi-function display.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MultiFunctionUnit {
    shown: MultiFunctionDisplay,
    levels: Levels,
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
    /// What it does on that with the satellite receivers.
    gps: gps_page::Work,
    /// What it does on that which works out a trip.
    trip: trip_page::Work,
    /// What it does with the flight plan.
    plan: PlanWork,
    /// What it highlights in the box with the way down, while the cursor is there.
    field: Option<ProfileField>,
    /// How its page shows the plan.
    view: PlanView,
    /// What it does on the page with the stored ones.
    catalogue: catalogue_page::Work,
    /// What it does on that with the checklists.
    checklists: checklist_page::Work,
    /// What the keys for a direct course and for procedures have opened, over whichever page is open.
    key: KeyWork,
    /// What it does in the window with the settings of the maps.
    map_settings: settings::Work,
    /// The frequency that the crew has just loaded, and into which field, until the deck takes it.
    loaded: Option<(LoadWindow, Place)>,
    /// The page from which the crew came to those of the flight plan.
    before_plan: Option<Title<'static>>,
    /// That from which it came to the checklists.
    before_checklists: Option<Title<'static>>,
}

impl MultiFunctionUnit {
    /// A unit that gets its power `now`. It has no page before its first step.
    #[must_use]
    pub fn new(now: Time) -> Self {
        Self {
            shown: MultiFunctionDisplay::default(),
            levels: Levels::new(Display::MultiFunction, "", now),
            turned: None,
            clear_held: None,
            cursor: None,
            user: Work::default(),
            waypoints: waypoint_page::Work::default(),
            nearest: nearest_page::Work::default(),
            setup: setup_page::Work::default(),
            system: system_page::Work::default(),
            gps: gps_page::Work::default(),
            trip: trip_page::Work::default(),
            plan: PlanWork::default(),
            field: None,
            view: PlanView::default(),
            catalogue: catalogue_page::Work::default(),
            checklists: checklist_page::Work::default(),
            key: KeyWork::default(),
            map_settings: settings::Work::default(),
            loaded: None,
            before_plan: None,
            before_checklists: None,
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
        let mut went = self.begin_step(now, counted.setup.pages);
        let given = Given {
            now,
            readings,
            database: &EmptyNavDb,
        };
        for act in acts {
            went = went.and(self.work_one(act, given, counted, Lent::default()));
        }
        went = went.and(counted.read_strip(now, readings).map_err(DeckError::from));
        self.finish_step(now, readings, counted, None, went)
    }

    /// Begins a step, with what the crew has `set` for the way from page to page.
    pub(crate) fn begin_step(&mut self, now: Time, set: PageNavigation) -> Result<(), DeckError> {
        self.system.begin_step();
        let mut went = self.begin(now);
        went = went.and(self.levels.advance(now).map_err(DeckError::from));
        self.close_window(now, set.time());
        went
    }

    pub(crate) fn work_one(
        &mut self,
        act: Act,
        given: Given<'_>,
        counted: &mut Counted,
        lent: Lent<'_>,
    ) -> Result<(), DeckError> {
        self.look_up(lent.checklists);
        let had_seen = !self.is_stored() && self.plan.has_seen(&counted.plan);
        let went = self.work_hand(act, given, counted, lent);
        // A window over the page can have changed the plan, which is no news to whoever works both.
        if had_seen && !self.is_stored() {
            self.plan.see(&counted.plan);
        }
        self.view_procedures(given, counted);
        went
    }

    fn work_hand(
        &mut self,
        act: Act,
        given: Given<'_>,
        counted: &mut Counted,
        mut lent: Lent<'_>,
    ) -> Result<(), DeckError> {
        let now = given.now;
        let checklists = lent.checklists;
        let north = counted.setup.units.north;
        self.setup.note_card(lent.profile_card.is_some());
        // The act before may have opened the page.
        self.waypoints
            .follow(self.shown.title, given, &counted.plan, north);
        self.nearest.follow(self.shown.title, given, counted);
        self.system.follow(given);
        if !self.plan.is_working() {
            // On the page with a stored plan it goes by the changes of that one.
            self.plan.notice(&counted.plan);
        }
        if self.work_load(act, now)
            || self.work_map(act, now, counted)
            || self.work_procedures(act, given, counted, lent.again())?
            || self.work_direct(act, given, counted, lent.again().stored)
            || self.work_viewed(act, given, counted)?
            || self.work_box(act, counted)
            || self.work_receivers(act, given, counted)
            || self.work_checklists(act, now, checklists)
        {
            return Ok(());
        }
        let is_done = self.work_catalogue(act, given, counted, lent.again().stored)?
            || self.work_trip(act, given, counted, lent.stored.as_deref())
            || self.work_user(act, given, counted);
        let went = if is_done {
            Ok(())
        } else {
            self.work_page(act, given, counted, lent.again())
        };
        went.and(self.open_stored(given, counted, lent.again().stored))?;
        self.load_into_stored(given, lent.stored);
        Ok(())
    }

    /// Does on any page what the hand does there.
    fn work_page(
        &mut self,
        act: Act,
        given: Given<'_>,
        counted: &mut Counted,
        lent: Lent<'_>,
    ) -> Result<(), DeckError> {
        let Given { now, readings, .. } = given;
        match act {
            Act::Softkey(slot) => self.press(slot, given, counted, lent),
            Act::LargeFms(clicks) => self.turn_large(clicks, given, counted),
            Act::SmallFms(clicks) => {
                self.turn_small(clicks, given, counted, lent.profile_card.as_deref())
            }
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
                self.enter(
                    given,
                    counted,
                    lent.profile_card.map(|card| card as &mut dyn ProfileCard),
                );
                self.store_plan(counted, lent.stored);
                Ok(())
            }
            Act::FlightPlan => self.turn_plan(now),
            Act::Range(clicks) => {
                self.turn_range(clicks, counted);
                Ok(())
            }
            // The deck does these for both displays.
            Act::AltimeterSetting(_)
            | Act::Radios(_)
            | Act::Autopilot(_)
            | Act::DisplayBackup
            | Act::Audio(_) => Ok(()),
            Act::DirectTo | Act::Procedures => Ok(()),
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
        card: Option<&dyn ProfileCard>,
        mut went: Result<(), DeckError>,
    ) -> Result<(), DeckError> {
        self.setup.note_card(card.is_some());
        went = went.and(self.go_to_map(now));
        self.shown.engine = *counted.strip.shown();
        let sources = Sources {
            now,
            readings,
            counted,
            engine: &self.shown.engine,
        };
        self.shown.data = sources.bar();
        self.shown.utility = self.utility(now, &counted.utility);
        self.shown.user = (self.shown.page == USER_POINTS).then(|| {
            let ground = counted.plan.whereabouts(now, readings).map(|ground| {
                let ground = ground.seen_from(counted.setup.units.north);
                (ground.here(), ground.east.valid())
            });
            self.user.page(&counted.points, ground, is_dark(now))
        });
        self.shown.units = counted.setup.units;
        self.shown.setup = self.setup_page(now, readings, counted, card);
        let names = self.turned.map(|_| self.names()).transpose();
        self.shown.window = names.unwrap_or_default();
        let row = self.levels.row(|key| self.state(key, counted));
        let row = row.map(|row| vertical::labelled(row, counted));
        self.shown.softkeys = self.labels(row.unwrap_or_default());
        self.user.name_key(&mut self.shown.softkeys);
        self.name_check();
        self.label_option(counted);
        let setup = &counted.setup.map;
        counted.maps.pages.name_key(&mut self.shown.softkeys, setup);
        for key in self.shown.softkeys.iter_mut().flatten() {
            if key.label == crate::traffic::ALT_MODE_KEY {
                key.choice = Some(crate::traffic::altitude_short(setup.traffic.altitude));
            } else if key.label == crate::traffic::MOTION_KEY {
                key.choice = Some(setup.traffic.vectors.label());
            }
        }
        went.and(names.map(|_| ()).map_err(DeckError::from))
            .and(row.map(|_| ()).map_err(DeckError::from))
    }

    /// What the page on which the system is set up shows, while it is open.
    fn setup_page(
        &self,
        now: Time,
        readings: &Readings<'_>,
        counted: &mut Counted,
        card: Option<&dyn ProfileCard>,
    ) -> Option<SetupPage> {
        Part::titled(self.shown.title)?;
        let moment = Moment::of(now, readings, counted);
        let set = Settings::on(self.shown.title, counted)?;
        Some(self.setup.page(&set, moment, is_dark(now), card))
    }

    /// Goes to the first page of all when there is none yet.
    fn begin(&mut self, now: Time) -> Result<(), DeckError> {
        if self.shown.page.is_empty() {
            self.open(self.first(Group::Map)?, now)?;
        }
        Ok(())
    }

    /// Shows it so light.
    pub(crate) const fn light(&mut self, intensity: Intensity) {
        self.shown.intensity = intensity;
    }

    /// Shows what the radios are tuned to.
    pub(crate) fn tune(&mut self, tuning: &Tuning) {
        let shown = &mut self.shown;
        tuning.show(&mut shown.navigation_radios, &mut shown.com_radios);
    }

    /// Closes the window when its `time` is over. When the clock was set back that begins anew.
    fn close_window(&mut self, now: Time, time: Duration) {
        self.turned = self
            .turned
            .map(|turned| turned.min(now))
            .filter(|turned| now.since(*turned).unwrap_or_default() < time);
    }

    /// Forgets that a key is held.
    pub(crate) const fn let_go(&mut self) {
        self.clear_held = None;
        self.checklists.let_go();
    }

    /// Shows the navigation map when the key that takes back was held for long enough.
    fn go_to_map(&mut self, now: Time) -> Result<(), DeckError> {
        let since = self.clear_held.and_then(|at| now.since(at));
        if since.is_none_or(|since| since < HELD) {
            return Ok(());
        }
        self.checklists.give_back();
        self.let_go();
        self.go_to_first(Group::Map, now)
    }

    /// Shows the first page of a group.
    fn go_to_first(&mut self, group: Group, now: Time) -> Result<(), DeckError> {
        self.go_to(self.first(group)?, now)
    }

    /// Shows a page, over which no menu and no window stays open.
    fn go_to(&mut self, page: Option<Title<'static>>, now: Time) -> Result<(), DeckError> {
        self.shown.menu = None;
        self.turned = None;
        self.shown.load = None;
        self.key.close();
        self.open(page, now)
    }

    /// Presses the key of the flight plan: its first page comes, and on a page of its group the one from
    /// which the crew came.
    fn turn_plan(&mut self, now: Time) -> Result<(), DeckError> {
        if self.shown.group != Group::FlightPlan {
            return self.go_to_first(Group::FlightPlan, now);
        }
        self.go_back(self.before_plan, now)
    }

    /// Shows the flight plan of the deck, or what the database has on a waypoint, if a page for that is open.
    pub(crate) fn show_plan(&mut self, given: Given<'_>, counted: &Counted) {
        let Given { now, readings, .. } = given;
        let north = counted.setup.units.north;
        self.waypoints
            .follow(self.shown.title, given, &counted.plan, north);
        let waypoint = || self.waypoints.page(given, &counted.plan, north);
        self.shown.waypoint = if self.has_procedures() {
            None
        } else {
            waypoint()
        };
        self.nearest.follow(self.shown.title, given, counted);
        self.shown.nearest = self.nearest.page(now);
        self.system.follow(given);
        self.shown.system = self.system.page(given, counted.faults);
        self.shown.receivers = self.gps.page(given, counted);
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
        self.shown.trip = self.trip.page(&sources);
        let lit = self.field(counted).filter(|_| !is_dark(now));
        let mut list = self.shown.plan.as_mut();
        list = list.filter(|_| self.shown.page == ACTIVE_PLAN);
        if let Some(list) = &mut list {
            counted.tell_altitudes(list, now, readings);
        }
        let way_down = list.is_some().then(|| {
            let navigation = counted.plan.navigation();
            VerticalProfile {
                lit,
                ..counted.vertical.figures(navigation)
            }
        });
        self.shown.around_plan = AroundPlan {
            columns: list.and_then(|list| self.view.show(list, &sources)),
            way_down,
        };
        let ground = counted.plan.whereabouts(now, readings);
        self.shown.key = self.key.shown(counted, &ground, now);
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

mod catalogue;
mod checklists;
mod hands;
mod keys;
mod map;
mod paging;
mod procedures;
mod receivers;
mod stored_page;
#[cfg(test)]
mod tests;
mod trip;
mod user;
mod vertical;
mod viewed;
