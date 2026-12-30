// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The map on the pages of the multi-function display.
//!
//! Not here yet: a map in the wide view of a flight plan.

use avionics_base::earth::LatLon;
use avionics_base::time::Time;

use super::catalogue::index;
use super::{MultiFunctionUnit, USER_POINTS};
use crate::around::Around;
use crate::catalogue_page::CATALOGUE;
use crate::deck::{Given, Lent};
use crate::engine_strip::{Counted, is_dark};
use crate::map::{Map, Mark, Room, Subject, Viewed};
use crate::plan_work::ACTIVE_PLAN;
use crate::unit::Act;
use crate::{nearest_page, waypoint_page};

/// The option of the page menu that opens the window with the settings of the maps.
pub(super) const SETTINGS: &str = "Map Settings";
/// The page that is all map.
const NAVIGATION_MAP: &str = "Navigation Map";
/// The page that shows surrounding traffic heading up.
const TRAFFIC_MAP: &str = "Traffic Map";
/// The dedicated relative terrain warning page (`TER-048`).
const TERRAIN_SVS: &str = "Terrain-SVS";
/// The page that displays FIS-B data-link weather products.
const WEATHER_DATA_LINK: &str = "Weather Data Link";

impl MultiFunctionUnit {
    /// How much of the page is a map. None: nothing.
    fn room(&self) -> Option<Room> {
        let (page, title) = (self.shown.page, self.shown.title);
        let has_column = || {
            self.is_of_waypoint()
                || nearest_page::Sort::of(title).is_some()
                || title == nearest_page::AIRSPACES
        };
        if self.key.loading().is_some() || has_column() {
            Some(Room::BesideColumn)
        } else if page == CATALOGUE || page == ACTIVE_PLAN && !self.view.is_wide {
            Some(Room::BesidePlan)
        } else {
            (page == NAVIGATION_MAP
                || page == TRAFFIC_MAP
                || page == TERRAIN_SVS
                || page == WEATHER_DATA_LINK)
                .then_some(Room::Whole)
        }
    }

    /// Whether the page tells of a waypoint. Its map has no arrow of the wind: requirement MAP-213.
    fn is_of_waypoint(&self) -> bool {
        waypoint_page::Sort::of(self.shown.title).is_some() || self.shown.page == USER_POINTS
    }

    /// Whether there is a map on the page.
    pub(super) fn has_map(&self) -> bool {
        self.room().is_some()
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
    pub(super) fn choose_of_map(&mut self, label: &str, now: Time, counted: &mut Counted) -> bool {
        if label == SETTINGS {
            self.map_settings.open();
        } else if self.choose_of_pointer(label, now, counted) {
            // The map shows it from now on.
        } else if self.has_map() && label == counted.maps.pages.detail().option() {
            counted.maps.pages.declutter();
        } else {
            return false;
        }
        self.shown.menu = None;
        true
    }

    /// Shows the map of the page, and the cursor in its menu and in the window with the settings.
    pub(crate) fn show_map(&mut self, given: Given<'_>, counted: &mut Counted, mut lent: Lent<'_>) {
        let room = self.room();
        self.follow_pointer(given.now, room, counted);
        if room.is_some() && !self.is_opened() {
            counted.maps.pages.follow_elev(given.database);
        }
        self.shown.map = room.map(|room| {
            let subject = self.subject(given, counted, &mut lent);
            let of = (self.map_choice(counted), room, subject);
            let is_reviewed = self.plan.leg(counted.plan.navigation()).is_some();
            let traffic_prefs = counted.setup.map.traffic;
            let traffic_badge = counted.traffic.badge(traffic_prefs);
            let terrain_badge = counted.terrain.badge(counted.setup.map.terrain);
            let weather = counted
                .setup
                .map
                .weather
                .badge(self.shown.page == WEATHER_DATA_LINK);
            let mut map = Map::of(of, given.now, given.readings, counted).reviewed(is_reviewed);
            if self.is_of_waypoint() {
                map.vectors.wind = None;
            }
            let mut map = if self.shown.page == TRAFFIC_MAP {
                map.as_traffic(traffic_badge)
            } else if self.shown.page == TERRAIN_SVS {
                map.as_terrain(terrain_badge)
            } else {
                map.with_traffic(traffic_prefs.overlay_on.then_some(traffic_badge))
                    .with_terrain(terrain_badge)
                    .with_weather(weather)
            };
            if let Some(layers) = lent.layers {
                layers.look(given, map.middle(), counted);
                if self.shown.page == TERRAIN_SVS {
                    layers.look_terrain(given, map.middle());
                }
                map.point_at(layers, false);
            }
            map
        });
        let (setup, is_dark) = (counted.setup.map, is_dark(given.now));
        if let Some(menu) = &mut self.shown.menu {
            menu.is_dark = is_dark;
        }
        self.shown.map_settings = self.map_settings.window(setup, is_dark);
    }

    /// What the map of the page is about. A way that the crew looks at is drawn first.
    fn subject(&self, given: Given<'_>, counted: &mut Counted, lent: &mut Lent<'_>) -> Subject {
        let shown = &self.shown;
        if self.key.loading().is_some() || shown.page == CATALOGUE {
            if let Some(middle) = self.preview(given, counted, lent) {
                return Subject::Preview(middle);
            }
            let airport = self.key.loading().and_then(|page| page.airport());
            return airport.map_or(Subject::Aircraft, |airport| {
                Subject::Waypoint(airport.into())
            });
        }
        let of_database = shown.waypoint.as_ref();
        let of_database = of_database.and_then(|page| page.waypoint.as_ref());
        let of_crew = shown.user.as_ref().and_then(|page| page.point.as_ref());
        let mark = of_database.map(Mark::from).or(of_crew.map(Mark::from));
        if let Some(mark) = mark {
            return Subject::Waypoint(mark);
        }
        let nearest = shown.nearest.as_ref();
        let nearest = nearest.and_then(|page| page.waypoints()?.selected.as_ref());
        nearest.map_or(Subject::Aircraft, |one| {
            Subject::Nearest((&one.waypoint).into())
        })
    }

    /// Draws the procedure or the stored plan that the crew looks at, unless that is there already. The middle of it.
    /// None: there is none, or nobody can tell where it leads.
    fn preview(
        &self,
        given: Given<'_>,
        counted: &mut Counted,
        lent: &mut Lent<'_>,
    ) -> Option<LatLon> {
        let now = given.now;
        let page = self.key.loading();
        let mut stored = lent.stored.as_deref_mut();
        let viewed = match page {
            Some(page) => page.seen_on_map(),
            None => self.catalogue.seen_on_map(stored.as_deref_mut()?),
        }?;
        let shows_missed = counted.setup.map.missed_approach;
        let pace = counted.plan.pace_ahead();
        let preview = &mut lent.layers.as_deref_mut()?.preview;
        if preview.is_due(now, viewed, shows_missed) {
            preview.begin(now, viewed, shows_missed);
            match viewed {
                Viewed::Stored { place, .. } => {
                    let plan = stored?.look(place, index(given, counted))?;
                    preview.draw(plan.legs(), &pace);
                }
                Viewed::Opened { number, .. } => {
                    let plan = stored?.opened(number)?.navigation().plan();
                    preview.draw(plan.legs(), &pace);
                }
                Viewed::Procedure(..) => {
                    let plan = page?.preview(&Around::of(given, counted)).ok()?;
                    preview.draw(plan.legs(), &pace);
                }
            }
        }
        preview.middle()
    }
}
