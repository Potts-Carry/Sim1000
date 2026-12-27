// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the multi-function display shows.
//!
//! As with the flight display, its unit works this out, and whoever draws the screen has this alone.

use avionics_base::readings::{Bearing, Knots, Reading};

use crate::engine_strip::EngineStrip;
use crate::menu::Menu;
use crate::navigation_map::NavigationMap;
use crate::pages::Group;
use crate::plan_list::PlanList;
use crate::radios::{ComRadio, NavRadio, Radios};
use crate::softkeys::levels::Row;
use crate::user_page::UserPage;
use crate::utility::UtilityPage;

/// More pages than any group has, with every option.
pub const MOST_PAGES: usize = 12;

/// How many lines of the active flight plan its page shows.
pub const PLAN_LINES: usize = 10;

/// A field of the data bar at the top.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Datum {
    /// The speed over the ground.
    GroundSpeed(Reading<Knots>),
    /// The track that leads along the plan, from magnetic north.
    DesiredTrack(Reading<Bearing>),
    /// The track over the ground, from magnetic north.
    Track(Reading<Bearing>),
    /// The time to the next waypoint. Nothing here knows a plan yet, so it is never known.
    TimeEnroute,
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
    pub data: [Datum; 4],
    /// The group of the page.
    pub group: Group,
    /// The page, as the window of the page groups lists it.
    pub page: &'static str,
    /// The title that the page has now.
    pub title: &'static str,
    /// What the window of the page groups lists, for as long as it is open.
    pub window: Option<PageNames>,
    /// The navigation map, while its page is open.
    pub map: Option<NavigationMap>,
    /// What stands on the page with the timers, while that is open.
    pub utility: Option<UtilityPage>,
    /// The active flight plan, while its page is open.
    pub plan: Option<PlanList<PLAN_LINES>>,
    /// What stands on the page with the waypoints of the crew, while that is open.
    pub user: Option<UserPage>,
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
            data: [
                Datum::GroundSpeed(Reading::default()),
                Datum::DesiredTrack(Reading::default()),
                Datum::Track(Reading::default()),
                Datum::TimeEnroute,
            ],
            group: Group::Map,
            page: "",
            title: "",
            window: None,
            map: None,
            utility: None,
            plan: None,
            user: None,
            menu: None,
            softkeys: Row::default(),
        }
    }
}
