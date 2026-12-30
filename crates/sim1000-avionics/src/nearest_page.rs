// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The pages of the multi-function display with the waypoints, frequencies, and airspaces around the aircraft:
//! 02177-03b#s5-3-nearest-airport, #s5-3-nearest-waypoints, #s5-4-nearest-airspace, and #s4-2.
//!
//! Not here yet: the loading of an approach.

use avionics_base::memory::Name;
use avionics_base::navdata::{ApproachGuidance, PointKind};

use crate::nearest::NearestList;
use crate::waypoint::Waypoint;
use crate::waypoint_page::{Beside, Facts};

pub mod airspaces;
mod facts;
mod frequencies;
mod work;

pub use frequencies::{
    FREQ_MOST, FREQ_SHOWN, FreqSection, FreqService, FrequencyEntry, FrequencySection,
    NearestFrequencies,
};
pub(crate) use work::Work;

use airspaces::AirspacesPage;

/// The title of the page with the airspaces.
pub(crate) const AIRSPACES: &str = "Nearest Airspaces";

/// What stands on one of these pages.
#[expect(
    clippy::large_enum_variant,
    reason = "nothing here allocates, and there is one of these for each display"
)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Nearby {
    /// On one with waypoints.
    Waypoints(NearestPage),
    /// On that with the airspaces.
    Airspaces(AirspacesPage),
}

impl Nearby {
    /// The one with waypoints.
    #[must_use]
    pub const fn waypoints(&self) -> Option<&NearestPage> {
        match self {
            Self::Waypoints(page) => Some(page),
            Self::Airspaces(_) => None,
        }
    }

    /// That with the airspaces.
    #[must_use]
    pub const fn airspaces(&self) -> Option<&AirspacesPage> {
        match self {
            Self::Airspaces(page) => Some(page),
            Self::Waypoints(_) => None,
        }
    }
}

/// So many waypoints are in sight at a time: 02177-03b#fig-5-32.
pub const LINES: usize = 12;
/// On the page of the airports, so many of them, of the frequencies and of the approaches of the one that is
/// selected: 02177-03b#fig-5-29.
pub const AIRPORTS: usize = 5;
/// The frequencies.
pub const FREQUENCIES: usize = 3;
/// The approaches.
pub const APPROACHES: usize = 4;

/// Which of the pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    /// That with airports.
    Airports,
    /// That with intersections.
    Intersections,
    /// That with beacons.
    Ndbs,
    /// That with VORs.
    Vors,
    /// That with visual reporting points.
    VisualPoints,
    /// That with the waypoints of the crew.
    UserPoints,
    /// That with the nearest ARTCC, FSS, and weather frequencies.
    Frequencies,
}

impl Sort {
    /// The one with this title.
    pub(crate) fn of(title: &str) -> Option<Self> {
        Some(match title {
            "Nearest Airports" => Self::Airports,
            "Nearest Intersections" => Self::Intersections,
            "Nearest NDB" => Self::Ndbs,
            "Nearest VOR" => Self::Vors,
            "Nearest VRP" => Self::VisualPoints,
            "Nearest User WPTS" => Self::UserPoints,
            "Nearest Frequencies" => Self::Frequencies,
            _ => return None,
        })
    }

    const fn kind(self) -> PointKind {
        match self {
            Self::Airports => PointKind::Airport,
            Self::Intersections => PointKind::Fix,
            Self::Ndbs => PointKind::Ndb,
            Self::Vors => PointKind::Vor,
            Self::VisualPoints => PointKind::VisualPoint,
            Self::UserPoints | Self::Frequencies => PointKind::User,
        }
    }

    /// How many waypoints are in sight.
    #[must_use]
    pub const fn lines(self) -> usize {
        match self {
            Self::Airports => AIRPORTS,
            _ => LINES,
        }
    }
}

/// Where the cursor of a page stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cursor {
    /// On the waypoint that is selected.
    Waypoint,
    /// On the designation of the runway.
    Runway,
    /// On a frequency, counted from the first of all.
    Frequency(usize),
    /// On an approach, counted in the same way.
    Approach(usize),
    /// On an ARTCC frequency entry on the nearest frequencies page.
    Artcc(usize),
    /// On an FSS frequency entry on the nearest frequencies page.
    Fss(usize),
    /// On a weather frequency entry on the nearest frequencies page.
    Wx(usize),
}

impl Cursor {
    /// The cursor placed on `place` of `section`.
    #[must_use]
    pub(crate) const fn of_section(section: FreqSection, place: usize) -> Self {
        match section {
            FreqSection::Artcc => Self::Artcc(place),
            FreqSection::Fss => Self::Fss(place),
            FreqSection::Wx => Self::Wx(place),
        }
    }

    /// The nearest frequencies section and index referenced by this cursor.
    #[must_use]
    pub(crate) const fn freq_section(self) -> Option<(FreqSection, usize)> {
        match self {
            Self::Artcc(place) => Some((FreqSection::Artcc, place)),
            Self::Fss(place) => Some((FreqSection::Fss, place)),
            Self::Wx(place) => Some((FreqSection::Wx, place)),
            Self::Waypoint | Self::Runway | Self::Frequency(_) | Self::Approach(_) => None,
        }
    }

    /// Where a softkey or an option of the menu puts it.
    fn of(label: &str) -> Option<Self> {
        Some(match label {
            "APT" | "VOR" | "Select Airport Window" | "Select VOR Window" => Self::Waypoint,
            "RNWY" | "Select Runway Window" => Self::Runway,
            "FREQ" | "Select Frequency Window" => Self::Frequency(0),
            "APR" | "Select Approach Window" => Self::Approach(0),
            "ARTCC" | "Select ARTCC Window" => Self::Artcc(0),
            "FSS" | "Select FSS Window" => Self::Fss(0),
            "WX" | "Select WX Window" => Self::Wx(0),
            _ => return None,
        })
    }
}

/// An approach to an airport.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShownApproach {
    /// What a crew calls it.
    pub title: Name<24>,
    /// What guides the crew at its end.
    pub guidance: ApproachGuidance,
}

/// The approaches to an airport, as many as are in sight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ApproachList {
    /// Those that are.
    pub lines: [Option<ShownApproach>; APPROACHES],
    /// How many are above the first of them.
    pub above: usize,
    /// How many there are.
    pub all: usize,
}

/// The waypoint that is selected, with what is told of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Selected {
    /// The waypoint. The name of one of the crew is what the crew has written about it.
    pub waypoint: Waypoint,
    /// What the database has on it. Of one of the crew there is nothing.
    pub facts: Option<Facts>,
    /// The ways to approach an airport. None: the database does not say.
    pub approaches: Option<ApproachList>,
    /// The waypoints from which one of the crew is told. For one that was entered without any that is the nearest VOR,
    /// which is assumed.
    pub references: [Option<Beside>; 2],
    /// The database cannot be read there, and may have more on it.
    pub is_unreadable: bool,
}

/// What the page shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NearestPage {
    /// Which page it is.
    pub sort: Sort,
    /// The waypoints.
    pub list: NearestList<LINES>,
    /// The one that is selected.
    pub selected: Option<Selected>,
    /// The ARTCC, FSS, and weather sections when on `Sort::Frequencies`.
    pub frequencies: Option<NearestFrequencies>,
    /// The cursor, while it is on.
    pub cursor: Option<Cursor>,
    /// It is in the dark half of its flashing.
    pub is_dark: bool,
}
