// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Tests for weather overlay preferences, softkeys, and Weather Data Link page mapping.

use avionics_base::navdata::EmptyNavDb;
use avionics_base::readings::Readings;
use avionics_base::time::{STEP, Time};

use super::*;
use crate::deck::{Given, Lent};
use crate::engine_strip::Counted;
use crate::multi_function_unit::MultiFunctionUnit;
use crate::pages::Group;
use crate::softkeys::levels::{Look, Softkey};
use crate::unit::{Act, FlightUnit};

struct Harness {
    mfd: MultiFunctionUnit,
    pfd: FlightUnit,
    counted: Counted,
    now: Time,
}

impl Harness {
    fn new() -> Self {
        let now = Time::START.after(STEP);
        let mut h = Self {
            mfd: MultiFunctionUnit::new(now),
            pfd: FlightUnit::new(now),
            counted: Counted::default(),
            now,
        };
        h.step_both([], []);
        h
    }

    fn step_both(
        &mut self,
        mfd_acts: impl IntoIterator<Item = Act>,
        pfd_acts: impl IntoIterator<Item = Act>,
    ) {
        self.now = self.now.after(STEP);
        self.mfd
            .step(self.now, &Readings::NONE, &mut self.counted, mfd_acts)
            .unwrap();
        self.pfd
            .step(self.now, &Readings::NONE, &mut self.counted, pfd_acts)
            .unwrap();
        let given = Given {
            now: self.now,
            readings: &Readings::NONE,
            database: &EmptyNavDb,
        };
        self.mfd.show_map(given, &mut self.counted, Lent::default());
        self.pfd.show_map(given, &mut self.counted, Lent::default());
    }

    fn press_mfd(&mut self, slot: u8) {
        self.step_both([Act::Softkey(slot)], []);
    }

    fn press_pfd(&mut self, slot: u8) {
        self.step_both([], [Act::Softkey(slot)]);
    }
}

fn key_of(row: &crate::softkeys::levels::Row, label: &str) -> Option<Softkey> {
    row.iter().flatten().find(|key| key.label == label).copied()
}

#[test]
fn prefs_toggle_and_subdue_legend_when_no_product_is_on() {
    let mut prefs = WeatherPrefs::default();
    assert!(!prefs.has_any());
    assert_eq!(prefs.state(LEGEND_KEY), Some(KeyState::Unavailable));
    assert_eq!(prefs.state(NEXRAD_KEY), Some(KeyState::Ready));
    assert_eq!(prefs.state(METAR_KEY), Some(KeyState::Ready));
    assert_eq!(prefs.state(WX_LEGEND_KEY), Some(KeyState::Ready));

    assert!(prefs.press(LEGEND_KEY));
    assert!(!prefs.wx_legend);

    assert!(prefs.press(NEXRAD_KEY));
    assert!(prefs.nexrad);
    assert!(prefs.has_any());
    assert_eq!(prefs.state(NEXRAD_KEY), Some(KeyState::On));
    assert_eq!(prefs.state(LEGEND_KEY), Some(KeyState::Ready));

    assert!(prefs.press(LEGEND_KEY));
    assert!(prefs.wx_legend);
    assert_eq!(prefs.state(LEGEND_KEY), Some(KeyState::On));

    assert!(prefs.press(METAR_KEY));
    assert!(prefs.metar);
    assert!(prefs.badge(false).shows_nexrad());
    assert!(prefs.badge(false).shows_metar());
    assert!(prefs.badge(false).shows_legend());
    assert!(!prefs.badge(false).shows_advisories());
    assert!(prefs.badge(true).shows_advisories());
}

/// [2: SYS-234] [2: SYS-236] [2: SYS-237]
#[test]
fn mfd_map_opt_weather_softkeys_and_weather_page_badge() {
    let mut h = Harness::new();

    // Open Map Opt (slot 3) on Navigation Map.
    h.press_mfd(3);
    let row = &h.mfd.shown().softkeys;
    assert_eq!(key_of(row, NEXRAD_KEY).unwrap().bar, Some(false));
    assert_eq!(key_of(row, METAR_KEY).unwrap().bar, Some(false));
    assert_eq!(key_of(row, LEGEND_KEY).unwrap().look, Look::Subdued);

    // Toggle NEXRAD (slot 7) and verify Legend (slot 10) becomes Plain, then toggle Legend.
    h.press_mfd(7);
    let row = &h.mfd.shown().softkeys;
    assert_eq!(key_of(row, NEXRAD_KEY).unwrap().bar, Some(true));
    assert_eq!(key_of(row, LEGEND_KEY).unwrap().look, Look::Plain);
    assert!(h.mfd.shown().map.unwrap().weather.nexrad);

    h.press_mfd(10);
    let shown = h.mfd.shown();
    assert_eq!(
        key_of(&shown.softkeys, LEGEND_KEY).unwrap().look,
        Look::Plain
    );
    assert!(shown.map.unwrap().weather.wx_legend);
    h.press_mfd(10);
    assert!(!h.mfd.shown().map.unwrap().weather.wx_legend);

    // Toggle METAR (slot 9).
    h.press_mfd(9);
    assert!(h.mfd.shown().map.unwrap().weather.metar);

    // Turn four clicks to Weather Data Link page in Map group.
    h.step_both([Act::SmallFms(4)], []);
    let shown = h.mfd.shown();
    assert_eq!(shown.group, Group::Map);
    assert_eq!(shown.page, "Weather Data Link");
    let badge = shown.map.unwrap().weather;
    assert!(badge.is_weather_page);
    assert!(badge.shows_advisories());
    assert!(badge.shows_lightning());
    assert!(badge.shows_cloud_tops());
}

/// [2: SYS-172] [2: SYS-173]
#[test]
fn pfd_map_hsi_weather_softkeys_follow_and_persist_in_setup() {
    let mut h = Harness::new();

    // Open Map/HSI (slot 2) on PFD and press WX LGND (5), NEXRAD (6), METAR (7).
    h.press_pfd(2);
    h.press_pfd(5);
    h.press_pfd(6);
    h.press_pfd(7);

    let row = &h.pfd.shown().softkeys;
    assert_eq!(key_of(row, WX_LEGEND_KEY).unwrap().bar, Some(true));
    assert_eq!(key_of(row, NEXRAD_KEY).unwrap().bar, Some(true));
    assert_eq!(key_of(row, METAR_KEY).unwrap().bar, Some(true));

    let map_setup = h.counted.setup.map;
    assert!(map_setup.weather.wx_legend);
    assert!(map_setup.weather.nexrad);
    assert!(map_setup.weather.metar);

    // Enable PFD Inset Map (Layout -> Inset Map).
    h.press_pfd(1);
    h.press_pfd(2);
    let badge = h.pfd.shown().over_ground.map.unwrap().weather;
    assert!(badge.shows_nexrad());
    assert!(badge.shows_metar());
    assert!(badge.shows_legend());
    assert!(!badge.shows_advisories());
}
