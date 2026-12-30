// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew has set on the pages `Aux - System Setup` and in windows of other pages, for both displays.
//!
//! It is plain data. The deck keeps it whichever display has power, and whoever runs the deck can hand it
//! to the next one, or write it down for the next flight. That it outlives a loss of power is assumed: the guide
//! says only that it can be saved under the name of a crew.
//!
//! Not here yet: the grids among the formats of a position, the protection of the autopilot, and the charts.

mod airspaces;
mod arrival;
mod audio;
mod backlight;
mod channels;
mod data_bar;
mod dme;
pub(crate) mod limits;
mod near_airports;
mod north;
mod page_navigation;
pub mod profiles;
mod qfe;
mod scale;
mod time;
mod transition;

pub use airspaces::{AirspaceAlerts, AirspaceKind};
pub use arrival::ArrivalAlert;
pub use audio::{Audio, Headset, Voice};
pub use backlight::{Backlight, Backlights, Intensity, Lit};
pub use channels::ChannelSpacing;
pub use data_bar::DataBar;
pub use dme::{Follows, Pairing};
pub use near_airports::NearAirports;
pub use north::North;
pub use page_navigation::PageNavigation;
pub(crate) use qfe::elevation;
pub use qfe::{Qfe, QfeMode, QfeReference};
pub use scale::ScaleChoice;
pub(crate) use time::begins_s;
pub use time::{TimeFormat, TimeSetting};
pub use transition::{Transition, TransitionAlert};

use serde::{Deserialize, Serialize};

use crate::map::MapSetup;

/// The unit of the temperatures on the flight display. Those of the engine have their own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum TemperatureUnit {
    /// Degrees Celsius.
    #[default]
    Celsius,
    /// Degrees Fahrenheit.
    Fahrenheit,
}

impl TemperatureUnit {
    /// So many degrees Celsius in this unit.
    #[must_use]
    pub fn of(self, celsius: f64) -> f64 {
        match self {
            Self::Celsius => celsius,
            Self::Fahrenheit => celsius * 1.8 + 32.0,
        }
    }

    /// The degrees Celsius of what is `shown` in this unit.
    pub(crate) fn celsius(self, shown: f64) -> f64 {
        match self {
            Self::Celsius => shown,
            Self::Fahrenheit => (shown - 32.0) / 1.8,
        }
    }
}

/// How a position is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum PositionFormat {
    /// Degrees, minutes and hundredths of a minute.
    #[default]
    Minutes,
    /// Degrees, minutes, seconds and tenths of a second.
    Seconds,
}

/// How long a waypoint that the crew makes is kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Storage {
    /// Until the crew deletes it.
    #[default]
    Normal,
    /// Until the displays lose their power.
    Temporary,
}

/// The units in which the displays show what they know.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Units {
    /// The north from which directions are counted.
    pub north: North,
    /// That of the temperatures.
    pub temperature: TemperatureUnit,
    /// How a position is written.
    pub position: PositionFormat,
}

/// Everything that is set. The default is what the pages go back to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Setup {
    /// The units of both displays.
    pub units: Units,
    /// How the time of day is told.
    pub time: TimeSetting,
    /// Where the altimeter setting flashes.
    pub transition: Transition,
    /// The alerts of the airspaces.
    pub airspaces: AirspaceAlerts,
    /// The alert of the arrival.
    pub arrival: ArrivalAlert,
    /// What the fields of the data bar tell, from the left.
    pub data_bar: DataBar,
    /// The scale of the course from the satellites.
    pub scale: ScaleChoice,
    /// How far apart the channels are on which the radios to talk with can be tuned.
    pub channels: ChannelSpacing,
    /// Which airports are among the nearest.
    pub near_airports: NearAirports,
    /// How the knob goes from page to page.
    pub pages: PageNavigation,
    /// What is set of the things that are heard.
    pub audio: Audio,
    /// What is set for every map. No page goes back to its default.
    pub map: MapSetup,
    /// How long a new waypoint of the crew is kept. No page goes back to its default.
    pub storage: Storage,
    /// Which navigation radio the distance measuring equipment follows, and its last frequency. No page goes back to
    /// its default, and it is kept over a loss of power.
    pub dme: Pairing,
    /// The altimeter for heights above a field. This alone goes with the altimeter setting and not with the rest,
    /// so it is not written down.
    #[serde(skip)]
    pub qfe: Qfe,
    /// How light the displays and their keys are. A screen that was turned down for the night does not begin the next
    /// day like that, so it is not written down either.
    #[serde(skip)]
    pub backlights: Backlights,
}

impl Setup {
    /// The same with what the first page sets as in `other`, but for the altimeter for heights above a field, which goes
    /// with its altimeter setting.
    #[must_use]
    pub(crate) const fn with_first_page_of(self, other: &Self) -> Self {
        Self {
            map: self.map,
            pages: self.pages,
            audio: self.audio,
            ..self.with_pages_of(other)
        }
    }

    /// The same with what the second page sets as in `other`.
    #[must_use]
    pub(crate) const fn with_second_page_of(self, other: &Self) -> Self {
        Self {
            pages: other.pages,
            audio: other.audio,
            ..self
        }
    }

    /// The same with everything that the pages for it set as in `other`. Four things are not theirs and stay: the
    /// altimeter for heights above a field, since its altimeter setting stays and would show them for altitudes
    /// without it, how long a waypoint is kept, the pairing of the distance measuring equipment, and the light of the
    /// displays.
    #[must_use]
    pub(crate) const fn with_pages_of(self, other: &Self) -> Self {
        let Self {
            qfe,
            storage,
            dme,
            backlights,
            ..
        } = self;
        Self {
            qfe,
            storage,
            dme,
            backlights,
            ..*other
        }
    }
}
