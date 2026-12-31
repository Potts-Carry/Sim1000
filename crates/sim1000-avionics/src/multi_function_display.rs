// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the multi-function display shows.
//!
//! As with the flight display, its unit works this out, and whoever draws the screen has this alone.

use crate::catalogue_page::{CataloguePage, StoredPage};
use crate::checklist_page::ChecklistPage;
use crate::data_bar::{Datum, FIELDS};
use crate::dead_reckoning::Placed;
use crate::direct_to::DirectWindow;
use crate::engine_strip::EngineStrip;
use crate::gps_page::GpsPage;
use crate::hold_window::HoldWindow;
use crate::key_window::KeyWindow;
use crate::load_frequency::LoadWindow;
use crate::map::{Map, MapSettings};
use crate::menu::Menu;
use crate::nearest_page::Nearby;
use crate::pages::Group;
use crate::plan_list::PlanList;
use crate::plan_view::AroundPlan;
use crate::procedure_loading::LoadingPage;
use crate::procedures::ProceduresWindow;
use crate::radios::{ComRadio, NavRadio, Radios};
use crate::setup::{DataBar, Intensity, Units};
use crate::setup_page::SetupPage;
use crate::softkeys::levels::Row;
use crate::system_page;
use crate::trip_page::TripPage;
use crate::user_page::UserPage;
use crate::utility::UtilityPage;
use crate::waypoint_page::WaypointPage;

/// More pages than any group has, with every option.
pub const MOST_PAGES: usize = 12;

/// How many lines of the active flight plan its page shows.
pub const PLAN_LINES: usize = 10;

/// The names of the pages in the group that is chosen, from the top.
pub type PageNames = [Option<&'static str>; MOST_PAGES];

/// The state of the multi-function display. The default is a display that has been told nothing yet
/// and has no page.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MultiFunctionDisplay {
    /// How light it is.
    pub intensity: Intensity,
    /// The radios for navigation, as on the flight display.
    pub navigation_radios: Radios<NavRadio>,
    /// The radios for talking, as on the flight display.
    pub com_radios: Radios<ComRadio>,
    /// The strip at the left, which every page has.
    pub engine: EngineStrip,
    /// The fields of the data bar from the left.
    pub data: [Placed<Datum>; FIELDS],
    /// The group of the page.
    pub group: Group,
    /// The page, as the window of the page groups lists it.
    pub page: &'static str,
    /// The title that the page has now.
    pub title: &'static str,
    /// What the window of the page groups lists, for as long as it is open.
    pub window: Option<PageNames>,
    /// What stands on the page with the timers, while that is open.
    pub utility: Option<UtilityPage>,
    /// The active flight plan, while its page is open.
    pub plan: Option<PlanList<PLAN_LINES>>,
    /// What stands beside its list and below that.
    pub around_plan: AroundPlan,
    /// What stands on the page with the stored flight plans, while that is open.
    pub catalogue: Option<CataloguePage>,
    /// What stands above the [list](Self::plan) while one of them is open.
    pub stored: Option<StoredPage>,
    /// What stands on the page with the waypoints of the crew, while that is open.
    pub user: Option<UserPage>,
    /// What stands on a page with a waypoint of the database, while one is open.
    pub waypoint: Option<WaypointPage>,
    /// What stands on a page with the nearest waypoints or airspaces, while one is open.
    pub nearest: Option<Nearby>,
    /// What stands on a page on which the system is set up, while one is open.
    pub setup: Option<SetupPage>,
    /// What stands on the page with the state of the system, while that is open.
    pub system: Option<system_page::Page>,
    /// What stands on the page with the satellite receivers, while that is open.
    pub receivers: Option<GpsPage>,
    /// What stands on the page that works out a trip, while that is open.
    pub trip: Option<TripPage>,
    /// Whether the aircraft has checklists. Without them their group has no tab.
    pub has_checklists: bool,
    /// What stands on the page with them, while that is open.
    pub checklist: Option<ChecklistPage>,
    /// The map, on a page that has one.
    pub map: Option<Map>,
    /// The window in which the maps are set up, for as long as it is open.
    pub map_settings: Option<MapSettings>,
    /// The units in which it shows what it knows.
    pub units: Units,
    /// The window over the page that loads a frequency, for as long as it is open.
    pub load: Option<LoadWindow>,
    /// What the keys for a direct course and for procedures have opened, over the page or in its place.
    pub key: Option<KeyWindow>,
    /// The page menu, for as long as it is open.
    pub menu: Option<Menu>,
    /// The labels of the softkeys.
    pub softkeys: Row,
}

impl Default for MultiFunctionDisplay {
    fn default() -> Self {
        let DataBar(items) = DataBar::default();
        Self {
            intensity: Intensity::FULL,
            navigation_radios: Radios::default(),
            com_radios: Radios::default(),
            engine: EngineStrip::default(),
            data: items.map(|item| Placed::Measured(Datum::unknown(item))),
            group: Group::Map,
            page: "",
            title: "",
            window: None,
            utility: None,
            plan: None,
            around_plan: AroundPlan::default(),
            catalogue: None,
            stored: None,
            user: None,
            waypoint: None,
            nearest: None,
            setup: None,
            system: None,
            receivers: None,
            trip: None,
            has_checklists: false,
            checklist: None,
            map: None,
            map_settings: None,
            units: Units::default(),
            load: None,
            key: None,
            menu: None,
            softkeys: Row::default(),
        }
    }
}

impl MultiFunctionDisplay {
    /// The window in which a waypoint is chosen to fly to direct, if it is open.
    #[must_use]
    pub const fn direct(&self) -> Option<&DirectWindow> {
        match &self.key {
            Some(KeyWindow::Direct(window)) => Some(window),
            _ => None,
        }
    }

    /// The `Hold at` window, if it is open (`FPL-150`).
    #[must_use]
    pub const fn hold(&self) -> Option<&HoldWindow> {
        match &self.key {
            Some(KeyWindow::Hold(window)) => Some(window),
            _ => None,
        }
    }

    /// The window with what can be done with procedures, if it is open.
    #[must_use]
    pub const fn procedures(&self) -> Option<&ProceduresWindow> {
        match &self.key {
            Some(KeyWindow::Procedures(window)) => Some(window),
            _ => None,
        }
    }

    /// The page on which a procedure is chosen, if it is open.
    #[must_use]
    pub const fn loading(&self) -> Option<&LoadingPage> {
        match &self.key {
            Some(KeyWindow::Loading(page)) => Some(page),
            _ => None,
        }
    }
}
