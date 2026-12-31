// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the knob and the keys beside the screen do on the multi-function display.

use avionics_base::readings::Readings;
use avionics_base::time::Time;

use super::map::SETTINGS;
use super::{MultiFunctionUnit, USER_POINTS, UTILITY};
use crate::around::Around;
use crate::catalogue_page::CATALOGUE;
use crate::deck::{DeckError, Given};
use crate::engine_strip::Counted;
use crate::load_frequency::{LoadWindow, Place};
use crate::map::Detail;
use crate::menu::Menu;
use crate::plan_work::{ACTIVE_PLAN, PlanOption, Stops};
use crate::setup::PageNavigation;
use crate::setup::profiles::ProfileCard;
use crate::setup_page::{Moment, Part, RESTORE, Settings, SetupPage, TransferKind};
use crate::stored_plans::StoredPlans;
use crate::unit::Act;
use crate::user_page::{here, is_on_ground};
use crate::utility::{Cursor, Reset};
use crate::waypoint::Waypoint;
use crate::waypoint_page::VIEW_DESTINATION;

impl MultiFunctionUnit {
    /// Works the window that loads a frequency while it is open. A key that opens something else closes it and does
    /// what it does without the window; the softkeys and the other knobs leave it open. Both are assumed. False: the
    /// hand is for something else.
    pub(super) fn work_load(&mut self, act: Act, now: Time) -> bool {
        let Some(window) = &mut self.shown.load else {
            return false;
        };
        match act {
            Act::LargeFms(clicks) | Act::SmallFms(clicks) => {
                window.turn(clicks);
                return true;
            }
            Act::Enter => self.loaded = window.chosen().map(|place| (*window, place)),
            Act::PushFms => {}
            Act::Clear => self.clear_held = Some(now),
            Act::Menu | Act::DirectTo | Act::Procedures | Act::FlightPlan => {
                self.shown.load = None;
                return false;
            }
            _ => return false,
        }
        self.shown.load = None;
        true
    }

    /// What the crew has just loaded, once.
    pub(crate) const fn take_loaded(&mut self) -> Option<(LoadWindow, Place)> {
        self.loaded.take()
    }

    /// Works the window for a direct course: its key opens and closes it, and while it is open it has the knob for
    /// the pages and the keys beside that. False: the hand is for something else.
    pub(super) fn work_direct(
        &mut self,
        act: Act,
        given: Given<'_>,
        counted: &mut Counted,
        stored: Option<&mut StoredPlans>,
    ) -> bool {
        match act {
            Act::DirectTo => self.turn_direct(given, counted, stored),
            Act::LargeFms(_) | Act::SmallFms(_) | Act::PushFms | Act::Enter | Act::Menu
                if self.key.is_direct() =>
            {
                self.key.work(act, &mut Around::of(given, counted));
            }
            Act::Clear if self.key.is_direct() => {
                self.clear_held = Some(given.now);
                self.key.work(act, &mut Around::of(given, counted));
            }
            _ => return false,
        }
        true
    }

    /// Opens the window with what the page has chosen, and closes one that is open. Basis of that: assumed, as on
    /// the flight display. What the page asks with its own menu or window goes, which is assumed too.
    fn turn_direct(
        &mut self,
        given: Given<'_>,
        counted: &Counted,
        stored: Option<&mut StoredPlans>,
    ) {
        if self.key.is_direct() {
            self.key.close();
            return;
        }
        if let Some(pointed) = self.pointed(counted) {
            self.close_questions();
            let index = given.index(&counted.points, &counted.plan);
            self.key.open_pointed(&pointed, &counted.plan, index);
            return;
        }
        let (leg, waypoint) = match self.plan.listed_leg() {
            None if self.is_stored() => (None, self.selected_stored(given, stored)),
            _ => self.plan.selected(counted.plan.navigation()),
        };
        let user = || self.user.point(&counted.points);
        let page = (self.shown.page == USER_POINTS).then(user).flatten();
        let page = waypoint
            .or_else(|| page.map(Waypoint::of_the_crew))
            .or_else(|| self.waypoints.chosen(&counted.plan, given.database))
            .or_else(|| self.nearest.chosen());
        self.close_questions();
        self.key
            .open_direct(leg, page, &counted.plan, given.database);
    }

    /// Presses the key that takes back: a menu closes, and otherwise what is entered at the cursor goes.
    pub(super) fn clear(&mut self, now: Time, counted: &Counted) {
        self.clear_held = Some(now);
        if self.shown.menu.take().is_some() {
            return;
        }
        if let Some(cursor) = &mut self.cursor {
            cursor.clear(&counted.utility);
        }
        self.waypoints.clear();
        self.setup.clear();
        self.system.clear();
        self.plan.clear(counted.plan.navigation());
    }

    /// Pushes the knob: a menu closes, and otherwise the cursor comes or goes, where there are fields.
    pub(super) fn push(&mut self) {
        if self.shown.menu.take().is_some() {
            return;
        }
        if self.shown.page == ACTIVE_PLAN {
            self.plan.push();
        }
        self.waypoints.push();
        self.nearest.push();
        self.system.push();
        if Part::titled(self.shown.title).is_some() {
            self.setup.push();
            if self.setup.has_transfer() {
                self.turned = None;
                return;
            }
        }
        self.cursor = match self.cursor {
            None if self.shown.page == UTILITY => Some(Cursor::default()),
            _ => None,
        };
        self.turned = None;
    }

    /// Confirms: the option that is highlighted, whose menu closes, or what is entered at the cursor.
    pub(super) fn enter(
        &mut self,
        given: Given<'_>,
        counted: &mut Counted,
        card: Option<&mut dyn ProfileCard>,
    ) {
        let (at, on_ground) = (
            here(given.readings, given.now),
            is_on_ground(given.readings, given.now),
        );
        if let Some(chosen) = self.shown.menu.as_ref().map(Menu::chosen) {
            self.enter_menu(chosen, given, counted, (at, on_ground), card.as_deref());
        } else if let Some(cursor) = &mut self.cursor {
            cursor.enter(&mut counted.utility);
        } else if self.setup.has_cursor() {
            let ends = counted.plan.field_elevations();
            if let Some(mut set) = Settings::on(self.shown.title, counted) {
                self.setup.enter(&mut set, ends, card);
            }
        } else if self.plan.is_working() {
            self.plan.enter(&mut Around::of(given, counted), at);
            self.go_down(counted);
        } else if let Some(khz) = self.frequency() {
            self.shown.load = LoadWindow::of(khz);
        } else if self.nearest.has_cursor() {
            self.nearest.enter();
        } else if self.waypoints.is_to_enter() {
            let index = given.index(&counted.points, &counted.plan);
            self.waypoints.enter(index, &counted.plan);
        } else if self.system.has_cursor() {
            self.system.confirm();
        }
    }

    fn enter_menu(
        &mut self,
        chosen: Option<&str>,
        given: Given<'_>,
        counted: &mut Counted,
        ground: (Option<avionics_base::earth::LatLon>, bool),
        card: Option<&dyn ProfileCard>,
    ) {
        if self.shown.page == USER_POINTS {
            let offer = |label| self.user.offers(label, &counted.points, ground);
            if let Some(offer) = chosen.and_then(offer) {
                self.user.take(offer, &mut Around::of(given, counted));
                self.user.stand(&counted.points);
                self.shown.menu = None;
            }
            return;
        }
        if let Some(reset) = chosen.and_then(Reset::of) {
            counted.utility.reset(reset, given.now);
            self.shown.menu = None;
        }
        if chosen.is_some_and(|label| {
            self.press_vertical(label, counted)
                || self.press_along(label, counted.plan.navigation())
        }) {
            return;
        }
        if chosen == Some(VIEW_DESTINATION) {
            self.waypoints
                .view_destination(&counted.plan, given.database);
            self.shown.menu = None;
        }
        if chosen.is_some_and(|label| {
            self.nearest.go_to(label)
                || self.system.work(label)
                || self.gps.work(label)
                || self.trip.work(label, &counted.plan)
        }) {
            self.shown.menu = None;
        }
        if chosen.is_some_and(|label| self.choose_of_map(label, given.now, counted)) {
            return;
        }
        if chosen == Some(RESTORE) {
            self.setup.ask();
            self.shown.menu = None;
        } else if chosen.is_some_and(|label| self.open_transfer(label, counted, card)) {
            return;
        }
        let navigation = counted.plan.navigation();
        let spot = self.plan.spot(navigation);
        let leg = self.plan.leg(navigation);
        let at = here(given.readings, given.now);
        if self.shown.page == ACTIVE_PLAN
            && let Some(hold) = chosen.and_then(|label| {
                let around = Around::of(given, counted);
                crate::hold_window::begin_menu_hold(label, leg, &around, at)
            })
        {
            self.shown.menu = None;
            self.key.open_hold(hold);
            return;
        }
        let navigation = counted.plan.navigation();
        let option = |label| PlanOption::of(label, navigation, spot);
        if let Some(option) = chosen.and_then(option) {
            self.plan.ask(option);
            self.shown.menu = None;
        }
    }

    /// What the page on which the system is set up shows, while it is open.
    pub(super) fn setup_page(
        &self,
        now: Time,
        readings: &Readings<'_>,
        counted: &mut Counted,
        card: Option<&dyn ProfileCard>,
    ) -> Option<SetupPage> {
        Part::titled(self.shown.title)?;
        let moment = Moment::of(now, readings, counted);
        let set = Settings::on(self.shown.title, counted)?;
        Some(
            self.setup
                .page(&set, moment, crate::engine_strip::is_dark(now), card),
        )
    }

    /// Opens a crew profile import/export window when `label` names one on a setup page.
    pub(super) fn open_transfer(
        &mut self,
        label: &str,
        counted: &mut Counted,
        card: Option<&dyn ProfileCard>,
    ) -> bool {
        let Some(kind) = TransferKind::of(label) else {
            return false;
        };
        if let Some(set) = Settings::on(self.shown.title, counted) {
            self.setup.open_transfer(kind, &set, card);
            self.shown.menu = None;
            self.turned = None;
            return true;
        }
        false
    }

    /// The frequency at the cursor of a page, kilohertz.
    fn frequency(&self) -> Option<u32> {
        let nearest = || self.nearest.frequency();
        self.waypoints.frequency().or_else(nearest)
    }

    pub(super) fn turn_large(
        &mut self,
        clicks: i8,
        given: Given<'_>,
        counted: &mut Counted,
    ) -> Result<(), DeckError> {
        match &mut self.cursor {
            Some(cursor) if self.shown.menu.is_none() => {
                cursor.large(clicks, &counted.utility);
                Ok(())
            }
            _ if self.setup.has_cursor() && self.shown.menu.is_none() => {
                if let Some(set) = Settings::on(self.shown.title, counted) {
                    self.setup.large(clicks, &set);
                }
                Ok(())
            }
            _ if self.waypoints.has_cursor() && self.shown.menu.is_none() => {
                self.waypoints
                    .large(clicks, given.index(&counted.points, &counted.plan));
                Ok(())
            }
            _ if self.nearest.has_cursor() && self.shown.menu.is_none() => {
                self.nearest.large(clicks);
                Ok(())
            }
            _ if self.system.has_cursor() && self.shown.menu.is_none() => {
                self.system.turn(clicks);
                Ok(())
            }
            _ if self.plan.is_working() && self.shown.menu.is_none() => {
                self.plan
                    .large(clicks, &Around::of(given, counted), Stops::Altitudes);
                Ok(())
            }
            _ => self.turn(clicks, (given.now, counted.setup.pages), Self::go_to_group),
        }
    }

    pub(super) fn turn_small(
        &mut self,
        clicks: i8,
        given: Given<'_>,
        counted: &mut Counted,
        card: Option<&dyn ProfileCard>,
    ) -> Result<(), DeckError> {
        match &mut self.cursor {
            Some(cursor) if self.shown.menu.is_none() => {
                cursor.small(clicks, &counted.utility);
                Ok(())
            }
            _ if self.setup.has_cursor() && self.shown.menu.is_none() => {
                if let Some(mut set) = Settings::on(self.shown.title, counted) {
                    self.setup.small(clicks, &mut set, card);
                }
                Ok(())
            }
            _ if self.waypoints.has_cursor() && self.shown.menu.is_none() => {
                let index = given.index(&counted.points, &counted.plan);
                self.waypoints
                    .small(clicks, index, &counted.plan, given.database);
                Ok(())
            }
            _ if self.nearest.has_cursor() && self.shown.menu.is_none() => {
                self.nearest.small(clicks);
                Ok(())
            }
            _ if self.system.has_cursor() && self.shown.menu.is_none() => {
                self.system.turn(clicks);
                Ok(())
            }
            _ if self.plan.is_working() && self.shown.menu.is_none() => {
                self.plan.small(clicks, &Around::of(given, counted));
                Ok(())
            }
            _ => self.turn(clicks, (given.now, counted.setup.pages), Self::go_to_page),
        }
    }

    /// Opens the menu of the page. One that is open stays as it is.
    pub(super) fn open_menu(
        &mut self,
        now: Time,
        readings: &Readings<'_>,
        counted: &Counted,
    ) -> Result<(), DeckError> {
        if self.shown.menu.is_none() {
            let (group, page) = (self.shown.group.name(), self.menu_page());
            let navigation = counted.plan.navigation();
            let spot = self.plan.spot(navigation);
            let ground = (here(readings, now), is_on_ground(readings, now));
            let is_available = |label: &str| {
                if self.key.offers(label) {
                    return true;
                }
                if page == USER_POINTS {
                    return self.user.offers(label, &counted.points, ground).is_some();
                }
                if page == CATALOGUE {
                    return self.catalogue.offers(label, ground.1);
                }
                if self.waypoints.offers(label, &counted.plan)
                    || self.nearest.offers(label)
                    || self.system.offers(label)
                    || self.gps.offers(label)
                    || self.trip.offers(label)
                {
                    return true;
                }
                let option = PlanOption::of(label, navigation, spot);
                Reset::of(label).is_some()
                    || label == RESTORE
                    || (self.setup.has_card() && TransferKind::of(label).is_some())
                    || self.offers_vertical(label, counted)
                    || self.offers_along(label, navigation)
                    || (page == ACTIVE_PLAN
                        && crate::hold_window::offers_menu_hold(
                            label,
                            &counted.plan,
                            self.plan.leg(navigation),
                            ground.0.is_some(),
                        ))
                    || label == SETTINGS
                    || self.offers_to_measure(label)
                    || label == Detail::All.option()
                    || option
                        .is_some_and(|option| option.is_available(navigation, counted.can_store))
            };
            let mut menu = Menu::of(group, page, is_available)?;
            menu.rename(Detail::All.option(), counted.maps.pages.detail().option());
            self.shown.menu = Some(menu);
            self.name_measuring(counted);
            self.plan.drop_unconfirmed();
            self.waypoints.drop_unconfirmed();
            self.setup.drop_unconfirmed();
            self.catalogue.drop_unconfirmed();
            self.trip.drop_unconfirmed();
            self.gps.drop_unconfirmed();
            self.checklists.drop_unconfirmed();
            self.turned = None;
        }
        Ok(())
    }

    /// Turns the knob: in the menu when that is open, otherwise in the window of the page groups. The first
    /// click opens the window, and does nothing else unless the crew has set it so.
    fn turn(
        &mut self,
        clicks: i8,
        (now, set): (Time, PageNavigation),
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
        let left = if opens && !set.changes_at_once {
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
