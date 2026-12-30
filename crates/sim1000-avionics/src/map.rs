// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The moving map: how far it reaches, which way is up, and how much stands on it.
//!
//! The deck has one range and one level of detail for the pages of the multi-function display, and one of each for
//! the map of the flight display, whichever screen shows that: 02177-03b#s5-2-decluttering-the-pfd-map. The
//! direction at the top the crew sets once for both. Whoever draws a map works out from this where a place of the
//! earth lies on it, for the symbols and for the ground beneath them alike.

mod airspaces;
mod auto_zoom;
mod extensions;
mod few;
mod marks;
pub(crate) mod on_flight;
mod pointer;
mod range;
mod route;
pub(crate) mod settings;
mod setup;
mod subject;
mod symbols;
mod vectors;

use avionics_base::earth::{LatLon, wrap_360};
use avionics_base::readings::Readings;
use avionics_base::time::Time;

use crate::dead_reckoning::Placed;
use crate::deck::Given;
use crate::engine_strip::Counted;
use crate::softkeys::Display;
use crate::softkeys::levels::Row;
use crate::terrain::{TerrainBadge, TerrainGrid, TerrainOverlayMode};
use crate::traffic::{TrafficBadge, TrafficView};
use crate::unit::nose;
use crate::weather::WeatherBadge;

pub use airspaces::{AirspaceRing, Airspaces, class_is_shown, shows_airspaces};
pub use auto_zoom::{AutoZoomSetup, ZoomedDisplays};
use auto_zoom::{Flown, Zoom};
pub use extensions::Extensions;
pub use few::{Few, ShortName, Spot, is_on_maps};
pub(crate) use marks::View;
pub use marks::{Airway, Mark, Marks};
use pointer::Pointer;
pub use pointer::{Extent, Pointed, Toward};
pub use range::{MapRange, RangeUnit};
pub use route::{Along, Line, Piece, Route, RoutePoint, Stands};
pub use settings::{
    Choice, MOST_CHOICES, MapSettings, SettingGroup, SettingLine, SettingList, SettingPart,
    SettingValue, TimeForm,
};
pub use setup::{CalloutSetup, Callouts, MapSetup, NorthUpAbove, Orientation};
pub(crate) use subject::Viewed;
pub use subject::{Preview, Room, Subject};
pub use symbols::{Symbol, SymbolKind, Symbols};
pub use vectors::{AltitudeArc, FuelRange, LookAhead, Reach, VectorSetup, Vectors, WindArrow};

/// The softkey that takes away more of what stands on the map.
pub(crate) const DETAIL_KEY: &str = "Detail";
/// The softkey that goes through the airways.
pub(crate) const AIRWAYS_KEY: &str = "AWY";

/// How much stands on a map: 02177-03b#tab-5-6.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Detail {
    /// Everything that is chosen.
    #[default]
    All,
    /// Without cities, roads, railways and the borders of states.
    Three,
    /// Also without airspaces, obstacles, the grid, and the radio stations and intersections.
    Two,
    /// Also without airports, and without the weather that is received.
    One,
}

impl Detail {
    /// How it stands on the softkey.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Three => "3",
            Self::Two => "2",
            Self::One => "1",
        }
    }

    /// The option of the page menu that goes on from it.
    pub(crate) const fn option(self) -> &'static str {
        match self {
            Self::All => "Declutter (Current Detail All)",
            Self::Three => "Declutter (Current Detail 3)",
            Self::Two => "Declutter (Current Detail 2)",
            Self::One => "Declutter (Current Detail 1)",
        }
    }

    /// The next level. After the last one everything is there again.
    const fn next(self) -> Self {
        match self {
            Self::All => Self::Three,
            Self::Three => Self::Two,
            Self::Two => Self::One,
            Self::One => Self::All,
        }
    }
}

/// What the crew has chosen for the map of one of the displays.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct MapChoice {
    range: MapRange,
    /// Whether it is the crew's.
    zoom: Zoom,
    detail: Detail,
    /// What the crew points with, while that is out.
    pointer: Option<Pointer>,
}

impl MapChoice {
    /// Turns the knob of the range by so many clicks, outwards positive.
    pub(crate) fn turn(&mut self, clicks: i8) {
        let before = self.range;
        self.range = before.turned(clicks);
        self.zoom = Zoom::Turned;
        self.centre_pointer(before);
    }

    /// How much stands on it.
    pub(crate) const fn detail(&self) -> Detail {
        self.detail
    }

    /// What there is to look for on it, about the aircraft if its place is known and on the maps.
    pub(crate) fn view(&self, now: Time, at: Option<LatLon>) -> Option<View> {
        let at = at.filter(|at| is_on_maps(*at))?;
        Some(View {
            now,
            at,
            range: self.range,
            detail: self.detail,
        })
    }

    /// Takes away one more level of what stands on it.
    pub(crate) const fn declutter(&mut self) {
        self.detail = self.detail.next();
    }

    /// Puts the level and the airways of `setup` beside the labels of their softkeys.
    pub(crate) fn name_key(&self, row: &mut Row, setup: &MapSetup) {
        for key in row.iter_mut().flatten() {
            if key.label == DETAIL_KEY {
                key.choice = Some(self.detail.label());
            } else if key.label == AIRWAYS_KEY {
                key.choice = Some(setup.symbols.airways());
            }
        }
    }
}

/// What lies on the maps, once for all displays of a deck, whose host [lends](crate::deck::Lent) it.
#[derive(Debug, Clone, PartialEq)]
pub struct Layers {
    /// The flight plan.
    pub route: Route,
    /// The way that the crew looks at on a page.
    pub preview: Preview,
    /// What there is in the region of the map of the pages.
    pub marks: Marks,
    /// What there is in the region of the map of the flight display.
    pub on_flight: Marks,
    /// Airspace boundaries in the region of the pages map.
    pub airspaces: Airspaces,
    /// Airspace boundaries in the region of the flight display inset map.
    pub airspaces_on_flight: Airspaces,
    /// Assessed traffic tracks for the traffic page and overlays.
    pub traffic: TrafficView,
    /// Resident local terrain elevation grid for SVT relief and `Terrain-SVS`.
    pub terrain: TerrainGrid,
    /// The lines that prolong the runways of the airports in the flight plan.
    pub extensions: Extensions,
    /// The database was asked in this step, which is once at most for all maps together.
    pub has_asked: bool,
}

impl Layers {
    /// Nothing lies on them.
    pub const NONE: Self = Self {
        route: Route::NONE,
        preview: Preview::NONE,
        marks: Marks::NONE,
        on_flight: Marks::NONE,
        airspaces: Airspaces::NONE,
        airspaces_on_flight: Airspaces::NONE,
        traffic: TrafficView::EMPTY,
        terrain: TerrainGrid::EMPTY,
        extensions: Extensions::NONE,
        has_asked: false,
    };

    /// Leaves nothing.
    pub(crate) fn clear(&mut self) {
        self.route.clear();
        self.preview.clear();
        self.marks.clear();
        self.on_flight.clear();
        self.airspaces.clear();
        self.airspaces_on_flight.clear();
        self.traffic.clear();
        self.terrain.clear();
        self.extensions.clear();
        self.has_asked = false;
    }

    /// Draws the plan anew, after the hands, which may have changed it.
    pub(crate) fn follow(&mut self, given: Given<'_>, counted: &Counted) {
        let MapSetup {
            missed_approach,
            symbols,
            traffic,
            terrain,
            svt,
            ..
        } = counted.setup.map;
        self.route.follow(given.now, counted, missed_approach);
        self.traffic = counted.traffic.snapshot(traffic, true);
        let needs_grid = svt.terrain || !matches!(terrain.overlay, TerrainOverlayMode::Off);
        if needs_grid
            && let Some(at) = counted
                .plan
                .whereabouts(given.now, given.readings)
                .either()
                .at
            && self.terrain.needs_sample(at)
        {
            self.terrain.sample_from(at, given.database);
        }
        let turn = (given.now, symbols.runway_extension.is_on);
        self.has_asked = self.extensions.follow(turn, &counted.plan, given.database);
    }

    /// Goes on with what there is in the region of the map of the pages, whose middle is `at`.
    pub(crate) fn look(&mut self, given: Given<'_>, at: Option<LatLon>, counted: &Counted) {
        let view = counted.maps.pages.view(given.now, at);
        let (symbols, within) = (
            &counted.setup.map.symbols,
            (given.database, &counted.points),
        );
        let may_ask = !self.has_asked;
        self.has_asked |= self.marks.follow(view, symbols, within, may_ask);
        let may_ask = !self.has_asked;
        self.has_asked |= self.airspaces.follow(view, given.database, may_ask);
    }

    /// Samples the local terrain grid around `at` when the dedicated `Terrain-SVS` page is open.
    pub(crate) fn look_terrain(&mut self, given: Given<'_>, at: Option<LatLon>) {
        if let Some(at) = at
            && self.terrain.needs_sample(at)
        {
            self.terrain.sample_from(at, given.database);
        }
    }

    /// The same for this `map` of the flight display. In the card of the compass there are no intersections:
    /// requirement MAP-189.
    pub(crate) fn look_on_flight(
        &mut self,
        given: Given<'_>,
        map: Option<&Map>,
        counted: &Counted,
    ) {
        let mut symbols = counted.setup.map.symbols;
        symbols.intersection.is_on &= map.is_some_and(|map| map.room != Room::Compass);
        let view = map.and_then(|map| counted.maps.flight.view(given.now, map.middle()));
        let within = (given.database, &counted.points);
        let may_ask = !self.has_asked;
        self.has_asked |= self.on_flight.follow(view, &symbols, within, may_ask);
        let may_ask = !self.has_asked;
        let air_view = view.filter(|_| map.is_some_and(|map| map.room != Room::Compass));
        self.has_asked |= self
            .airspaces_on_flight
            .follow(air_view, given.database, may_ask);
    }
}

impl Default for Layers {
    fn default() -> Self {
        Self::NONE
    }
}

/// What the crew has chosen for the maps of the deck.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Maps {
    /// That of the flight display.
    pub(crate) flight: MapChoice,
    /// Where this display has it.
    pub(crate) on_flight: on_flight::OnFlight,
    /// That of the pages.
    pub(crate) pages: MapChoice,
}

impl Maps {
    /// Chooses the ranges of the maps that do so by themselves.
    pub(crate) fn zoom(given: Given<'_>, counted: &mut Counted) {
        let flown = Flown::of(given, counted);
        let setup = &counted.setup.map.auto_zoom;
        counted.maps.flight.zoom(Display::Flight, setup, &flown);
        counted
            .maps
            .pages
            .zoom(Display::MultiFunction, setup, &flown);
    }
}

/// A map as a display shows it. The default is that of a display that has been told nothing yet.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Map {
    /// How much of the screen it has.
    pub room: Room,
    /// What it is about.
    pub subject: Subject,
    /// How far it is from its middle to the ring.
    pub range: MapRange,
    /// It has chosen that by itself.
    pub is_auto: bool,
    /// How much stands on it.
    pub detail: Detail,
    /// Which altitudes stand beside the points of the flight plan.
    pub callouts: Callouts,
    /// Which way is up. It is north also while nobody knows the direction that the crew has set.
    pub orientation: Orientation,
    /// The direction at the top, in degrees from true north.
    pub up_deg: f64,
    /// Where the aircraft is, measured or reckoned. Without a place there is nothing on a map that is about it.
    pub at: Placed<Option<LatLon>>,
    /// Where its nose points, in degrees from true north.
    pub nose_deg: Option<f64>,
    /// How far magnetic north lies to the east of true north there, degrees.
    pub east_deg: Option<f64>,
    /// The runways of the airports in the flight plan are prolonged.
    pub has_extensions: bool,
    /// The crew looks at the legs of the flight plan.
    pub is_reviewed: bool,
    /// Whether this map is the dedicated traffic display (heading up, no nav symbols).
    pub is_traffic: bool,
    /// Traffic status badge when traffic is shown on this map (dedicated page or overlay).
    pub traffic: Option<TrafficBadge>,
    /// Whether this map is the dedicated `Map - Terrain-SVS` page.
    pub is_terrain: bool,
    /// Terrain overlay and alert status when terrain display or alerting is active.
    pub terrain: Option<TerrainBadge>,
    /// Data-link weather overlay flags for this map.
    pub weather: WeatherBadge,
    /// Where the aircraft will be, and the wind.
    pub vectors: Vectors,
    /// What the crew points at.
    pub pointer: Option<Pointed>,
}

impl Map {
    /// The map with this choice, at `now`. North is up where the aircraft is not in the middle: requirement MAP-275.
    /// On the card of the compass the nose is, and while the pointer is out what was up when it came.
    pub(crate) fn of(
        (choice, room, subject): (MapChoice, Room, Subject),
        now: Time,
        readings: &Readings<'_>,
        counted: &Counted,
    ) -> Self {
        let found = counted.plan.whereabouts(now, readings);
        let ground = found.either();
        let nose = nose(readings, now).magnetic.valid();
        let both = nose.zip(ground.east.valid());
        let nose_deg = both.map(|(nose, east)| wrap_360(nose.0 + east.0));
        let wanted = match (room, subject.middle()) {
            (Room::Compass, _) => Orientation::Heading,
            (_, Some(_)) => Orientation::North,
            (_, None) => counted.setup.map.orientation_at(choice.range),
        };
        let up_deg = match wanted {
            Orientation::North => Some(0.0),
            Orientation::Track => ground.track.valid().map(|track| track.0),
            Orientation::Heading => nose_deg,
        };
        let up = up_deg.map_or((Orientation::North, 0.0), |up_deg| (wanted, up_deg));
        let (orientation, up_deg) = choice.pointed_up().unwrap_or(up);
        Self {
            room,
            subject,
            range: choice.range,
            is_auto: choice.zoom == Zoom::Chosen,
            detail: choice.detail,
            callouts: counted.setup.map.callouts.at(choice.range),
            orientation,
            up_deg,
            at: found.map(|ground| ground.at),
            nose_deg,
            east_deg: ground.east.valid().map(|east| east.0),
            has_extensions: !matches!(subject, Subject::Preview(_))
                && counted.setup.map.symbols.has(
                    SymbolKind::RunwayExtension,
                    choice.range,
                    choice.detail,
                ),
            is_reviewed: false,
            is_traffic: false,
            traffic: None,
            is_terrain: false,
            terrain: None,
            weather: counted.setup.map.weather.badge(false),
            vectors: Vectors::of(room, now, readings, counted),
            pointer: Pointed::of(&choice, now, &found, counted),
        }
    }

    /// Marks this map as the dedicated heading-up traffic display.
    pub(crate) const fn as_traffic(mut self, badge: TrafficBadge) -> Self {
        self.is_traffic = true;
        self.orientation = Orientation::Heading;
        self.up_deg = match self.nose_deg {
            Some(deg) => deg,
            None => self.up_deg,
        };
        self.traffic = Some(badge);
        self
    }

    /// Attaches traffic overlay status to this navigation map when enabled.
    pub(crate) const fn with_traffic(mut self, badge: Option<TrafficBadge>) -> Self {
        self.traffic = badge;
        self
    }

    /// Marks this map as the dedicated `Map - Terrain-SVS` page.
    pub(crate) const fn as_terrain(mut self, mut badge: TerrainBadge) -> Self {
        badge.overlay = TerrainOverlayMode::Relative;
        self.is_terrain = true;
        self.terrain = Some(badge);
        self
    }

    /// Attaches terrain overlay/alert status when enabled or alerting.
    pub(crate) const fn with_terrain(mut self, badge: TerrainBadge) -> Self {
        if !matches!(badge.overlay, TerrainOverlayMode::Off)
            || badge.alert.is_some()
            || badge.testing
            || badge.is_inhibited
        {
            self.terrain = Some(badge);
        }
        self
    }

    /// Sets the data-link weather overlay flags for this map.
    pub(crate) const fn with_weather(mut self, weather: WeatherBadge) -> Self {
        self.weather = weather;
        self
    }

    /// The same while the crew looks at the legs of the flight plan, if `is_so`.
    pub(crate) const fn reviewed(mut self, is_so: bool) -> Self {
        self.is_reviewed = is_so;
        self
    }

    /// Whether it says which way is up, and where the wind blows: requirement MAP-073.
    #[must_use]
    pub fn tells_directions(&self) -> bool {
        let looks_elsewhere = self.is_reviewed || self.pointer.is_some();
        self.orientation == Orientation::North || !looks_elsewhere
    }

    /// The waypoints that stand out on it: what it is about, and what the crew points at if that is another one.
    pub fn marked(&self) -> impl Iterator<Item = &Mark> {
        let subject = self.subject.mark();
        let under = self.pointer.as_ref().and_then(|its| its.under.as_ref());
        subject
            .into_iter()
            .chain(under.filter(|_| under != subject))
    }

    /// What is in the middle of its ring. None: nobody knows where that is, or it [is off the maps](Self::is_off_maps).
    #[must_use]
    pub fn middle(&self) -> Option<LatLon> {
        self.about().filter(|at| is_on_maps(*at))
    }

    /// What it is about lies so near to a pole that there is no map of it: requirement MAP-289.
    #[must_use]
    pub fn is_off_maps(&self) -> bool {
        self.about().is_some_and(|at| !is_on_maps(at))
    }

    fn about(&self) -> Option<LatLon> {
        let pointed = self.pointer.map(|pointer| pointer.middle);
        let about = pointed.or(self.subject.middle()).or(self.at.either());
        about.filter(|at| at.is_on_earth())
    }
}

#[cfg(test)]
pub(crate) mod tests;
