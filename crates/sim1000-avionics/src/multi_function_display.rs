// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the multi-function display shows.
//!
//! As with the flight display, its unit works this out, and whoever draws the screen has this alone.

use core::time::Duration;

use avionics_base::readings::{Bearing, Knots, Reading};

use crate::dead_reckoning::Placed;
use crate::direct_to::DirectWindow;
use crate::engine_strip::EngineStrip;
use crate::load_frequency::LoadWindow;
use crate::menu::Menu;
use crate::nearest_page::NearestPage;
use crate::pages::Group;
use crate::plan_list::PlanList;
use crate::radios::{ComRadio, NavRadio, Radios};
use crate::setup::Units;
use crate::setup_page::SetupPage;
use crate::softkeys::levels::Row;
use crate::user_page::UserPage;
use crate::utility::UtilityPage;
use crate::waypoint_page::WaypointPage;

/// More pages than any group has, with every option.
pub const MOST_PAGES: usize = 12;

/// How many lines of the active flight plan its page shows.
pub const PLAN_LINES: usize = 10;

/// A field of the data bar at the top.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Datum {
    /// The speed over the ground.
    GroundSpeed(Reading<Knots>),
    /// The course of the active leg in whole degrees from 1 to 360 from magnetic north, as the compass has it.
    DesiredTrack(Option<u16>),
    /// The track over the ground, from magnetic north.
    Track(Reading<Bearing>),
    /// The time to the end of the active leg.
    TimeEnroute(Option<Duration>),
}

/// The names of the pages in the group that is chosen, from the top.
pub type PageNames = [Option<&'static str>; MOST_PAGES];

/// The state of the multi-function display. The default is a display that has been told nothing yet
/// and has no page.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MultiFunctionDisplay {
    /// The radios for navigation, as on the flight display.
    pub navigation_radios: Radios<NavRadio>,
    /// The radios for talking, as on the flight display.
    pub com_radios: Radios<ComRadio>,
    /// The strip at the left, which every page has.
    pub engine: EngineStrip,
    /// The fields of the data bar from the left.
    pub data: Placed<[Datum; 4]>,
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
    /// What stands on the page with the waypoints of the crew, while that is open.
    pub user: Option<UserPage>,
    /// What stands on a page with a waypoint of the database, while one is open.
    pub waypoint: Option<WaypointPage>,
    /// What stands on a page with the nearest waypoints, while one is open.
    pub nearest: Option<NearestPage>,
    /// What stands on a page on which the system is set up, while one is open.
    pub setup: Option<SetupPage>,
    /// The units in which it shows what it knows.
    pub units: Units,
    /// The window over the page that loads a frequency, for as long as it is open.
    pub load: Option<LoadWindow>,
    /// The window over the page in which a waypoint is chosen to fly to direct, for as long as it is open.
    pub direct: Option<DirectWindow>,
    /// The page menu, for as long as it is open.
    pub menu: Option<Menu>,
    /// The labels of the softkeys.
    pub softkeys: Row,
}

impl Default for MultiFunctionDisplay {
    fn default() -> Self {
        Self {
            navigation_radios: Radios::default(),
            com_radios: Radios::default(),
            engine: EngineStrip::default(),
            data: Placed::Measured([
                Datum::GroundSpeed(Reading::default()),
                Datum::DesiredTrack(None),
                Datum::Track(Reading::default()),
                Datum::TimeEnroute(None),
            ]),
            group: Group::Map,
            page: "",
            title: "",
            window: None,
            utility: None,
            plan: None,
            user: None,
            waypoint: None,
            nearest: None,
            setup: None,
            units: Units::default(),
            load: None,
            direct: None,
            menu: None,
            softkeys: Row::default(),
        }
    }
}
