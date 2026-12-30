// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The moving map: how far it reaches, which way is up, and how much stands on it.
//!
//! The deck has one range and one level of detail for the pages of the multi-function display, and one of each for
//! the map of the flight display, whichever screen shows that: 02177-03b#s5-2-decluttering-the-pfd-map. The
//! direction at the top the crew sets once for both. Whoever draws a map works out from this where a place of the
//! earth lies on it, for the symbols and for the ground beneath them alike.
//!
//! Not here yet: the map pointer, the range that goes by the next waypoint, and what stands on the map.

mod range;

use avionics_base::earth::wrap_360;
use avionics_base::readings::Readings;
use avionics_base::time::Time;
use serde::{Deserialize, Serialize};

use crate::engine_strip::Counted;
use crate::softkeys::levels::Row;
use crate::unit::nose;

pub use range::{MapRange, RangeUnit};

/// The softkey that takes away more of what stands on the map.
pub(crate) const DETAIL_KEY: &str = "Detail";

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

/// Which way is up on a map.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Orientation {
    /// North.
    #[default]
    North,
    /// The way of the aircraft over the ground.
    Track,
    /// Its nose.
    Heading,
}

impl Orientation {
    /// What the map says of it.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::North => "NORTH UP",
            Self::Track => "TRK UP",
            Self::Heading => "HDG UP",
        }
    }
}

/// The range from which on north is up, whatever else is set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct NorthUpAbove {
    /// Whether there is one.
    pub is_on: bool,
    /// It, which stays while it is off.
    pub range: MapRange,
}

impl Default for NorthUpAbove {
    fn default() -> Self {
        Self {
            is_on: false,
            range: MapRange::LARGEST,
        }
    }
}

/// What the crew sets for every map.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct MapSetup {
    /// Which way is up.
    pub orientation: Orientation,
    /// From which range on it is north all the same.
    pub north_up_above: NorthUpAbove,
}

impl MapSetup {
    /// The way that is up at this range.
    fn orientation_at(self, range: MapRange) -> Orientation {
        let above = self.north_up_above;
        if above.is_on && range >= above.range {
            Orientation::North
        } else {
            self.orientation
        }
    }
}

/// What the crew has chosen for the map of one of the displays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct MapChoice {
    range: MapRange,
    detail: Detail,
}

impl MapChoice {
    /// Turns the knob of the range by so many clicks, outwards positive.
    pub(crate) fn turn(&mut self, clicks: i8) {
        self.range = self.range.turned(clicks);
    }

    /// How much stands on it.
    pub(crate) const fn detail(&self) -> Detail {
        self.detail
    }

    /// Takes away one more level of what stands on it.
    pub(crate) const fn declutter(&mut self) {
        self.detail = self.detail.next();
    }

    /// Puts the level beside the label of its softkey.
    pub(crate) fn name_key(&self, row: &mut Row) {
        for key in row.iter_mut().flatten() {
            if key.label == DETAIL_KEY {
                key.choice = Some(self.detail.label());
            }
        }
    }
}

/// The maps of the deck.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Maps {
    /// That of the flight display.
    pub(crate) flight: MapChoice,
    /// That of the pages.
    pub(crate) pages: MapChoice,
}

/// A map as a display shows it. The default is that of a display that has been told nothing yet.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Map {
    /// How far it is from the aircraft to the ring round it.
    pub range: MapRange,
    /// How much stands on it.
    pub detail: Detail,
    /// Which way is up. It is north also while nobody knows the direction that the crew has set.
    pub orientation: Orientation,
    /// The direction at the top, in degrees from true north.
    pub up_deg: f64,
}

impl Map {
    /// The map with this choice, at `now`.
    pub(crate) fn of(
        choice: MapChoice,
        now: Time,
        readings: &Readings<'_>,
        counted: &Counted,
    ) -> Self {
        let ground = counted.plan.whereabouts(now, readings);
        let ground = ground.either();
        let wanted = counted.setup.map.orientation_at(choice.range);
        let up_deg = match wanted {
            Orientation::North => Some(0.0),
            Orientation::Track => ground.track.valid().map(|track| track.0),
            Orientation::Heading => {
                let nose = nose(readings, now).magnetic.valid();
                let both = nose.zip(ground.east.valid());
                both.map(|(nose, east)| wrap_360(nose.0 + east.0))
            }
        };
        Self {
            range: choice.range,
            detail: choice.detail,
            orientation: up_deg.map_or(Orientation::North, |_| wanted),
            up_deg: up_deg.unwrap_or(0.0),
        }
    }
}

#[cfg(test)]
pub(crate) mod tests;
