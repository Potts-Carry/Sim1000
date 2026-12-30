// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The map on the pages of the multi-function display.
//!
//! Not here yet: the maps of the other pages than the one that is all map.

use avionics_base::time::Time;

use super::MultiFunctionUnit;
use crate::deck::Given;
use crate::engine_strip::{Counted, is_dark};
use crate::map::Map;
use crate::unit::Act;

/// The option of the page menu that opens the window with the settings of the maps.
pub(super) const SETTINGS: &str = "Map Settings";
/// The page that is all map.
const NAVIGATION_MAP: &str = "Navigation Map";

impl MultiFunctionUnit {
    /// Whether there is a map on the page.
    pub(super) fn has_map(&self) -> bool {
        self.shown.page == NAVIGATION_MAP
    }

    /// Turns the knob of the range, which does nothing on a page without a map.
    pub(super) fn turn_range(&self, clicks: i8, counted: &mut Counted) {
        if self.has_map() {
            counted.maps.pages.turn(clicks);
        }
    }

    /// Takes away one more level of what stands on the map, and tells the menu if it is open.
    pub(super) fn declutter(&mut self, counted: &mut Counted) {
        let choice = &mut counted.maps.pages;
        let before = choice.detail().option();
        choice.declutter();
        if let Some(menu) = &mut self.shown.menu {
            menu.rename(before, choice.detail().option());
        }
    }

    /// Does `act` in the window with the settings. False: it is not for that.
    pub(super) fn work_map(&mut self, act: Act, now: Time, counted: &mut Counted) -> bool {
        let is_done = self.map_settings.work(act, &mut counted.setup.map);
        if is_done && act == Act::Clear {
            self.clear_held = Some(now);
        }
        is_done
    }

    /// Does the option of the page menu with this label. False: it is none of the map.
    pub(super) fn choose_of_map(&mut self, label: &str, counted: &mut Counted) -> bool {
        if label == SETTINGS {
            self.map_settings.open();
        } else if self.has_map() && label == counted.maps.pages.detail().option() {
            counted.maps.pages.declutter();
        } else {
            return false;
        }
        self.shown.menu = None;
        true
    }

    /// Shows the map of the page.
    pub(super) fn show_map(&mut self, given: Given<'_>, counted: &Counted) {
        let map = || Map::of(counted.maps.pages, given.now, given.readings, counted);
        self.shown.map = self.has_map().then(map);
        let (setup, is_dark) = (counted.setup.map, is_dark(given.now));
        self.shown.map_settings = self.map_settings.window(setup, is_dark);
    }
}
