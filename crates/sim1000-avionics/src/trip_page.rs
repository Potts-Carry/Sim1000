// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page that works out a trip: how long a way takes and how much fuel, by what the sensors say or by what the
//! crew enters.
//!
//! Not here yet: the small map of the way, with its softkey, and the safe altitude along it, for which no database
//! has the figures.

use core::time::Duration;

use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_base::readings::{AltimeterSetting, PressureUnit};

use crate::dead_reckoning::Placed;
use crate::navigation_status::Ahead;
use crate::setup::TimeFormat;
use crate::setup_page::NumberEntry;
use crate::user_page::Entry as NameEntry;
use crate::waypoint::Duplicates;

mod chosen;
mod fields;
mod figures;
mod sensed;
mod ways;
mod work;

pub(crate) use chosen::Chosen;
pub use fields::{Field, figures};
pub use figures::{FuelStats, Inputs, OtherStats, TripStats};
pub(crate) use work::{HERE_OPTION, Work};

/// Its title.
pub(crate) const TRIP: &str = "Trip Planning";

/// From where the page has what goes into its figures.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Mode {
    /// From the sensors.
    #[default]
    Automatic,
    /// From the crew.
    Manual,
}

impl Mode {
    /// Its name on the page.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Automatic => "Automatic",
            Self::Manual => "Manual",
        }
    }
}

/// The legs of a flight plan for which the figures are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Legs {
    /// The whole plan, or what is left of the active one.
    #[default]
    All,
    /// To the end of the leg with this number, the first of which is 1. In a stored plan it begins with the leg, and
    /// in the active one where the aircraft is.
    Leg(usize),
}

/// An end of the way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum End {
    /// There is none, or it has no name.
    #[default]
    Unknown,
    /// Where the aircraft is.
    Here,
    /// A waypoint.
    Waypoint(Ident),
}

/// What is being entered in the field of the cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Entry {
    /// Nothing.
    #[default]
    Nothing,
    /// A number.
    Number(NumberEntry),
    /// The name of a waypoint.
    Name(NameEntry),
}

/// The cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cursor {
    /// Where it stands.
    pub field: Field,
    /// What the crew enters there.
    pub entry: Entry,
    /// It is in the dark half of its flashing.
    pub is_dark: bool,
}

/// What the page shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TripPage {
    /// From where it has what goes in.
    pub mode: Mode,
    /// The way is the one between two waypoints that the crew chooses, and not one of a flight plan.
    pub is_by_waypoints: bool,
    /// The number of the plan, which is 0 for the active one.
    pub plan: usize,
    /// How much of it.
    pub legs: Legs,
    /// The two ends of the way.
    pub ends: [End; 2],
    /// Exact coordinates of the two ends when known, for drawing the trip mini-map.
    pub ends_at: [Option<LatLon>; 2],
    /// What goes in.
    pub inputs: Inputs,
    /// The time of the departure in the form that the crew has chosen.
    pub departure: Option<Duration>,
    /// The altimeter setting in the unit that the crew has chosen. The figures go by the one that is set.
    pub setting: Option<AltimeterSetting>,
    /// The form of the time, and the unit of the setting.
    pub told_in: (TimeFormat, PressureUnit),
    /// The speed over the ground is only reckoned.
    pub is_speed_reckoned: bool,
    /// The way begins or ends where the aircraft is, and that place is only reckoned.
    pub is_way_reckoned: bool,
    /// The figures of the way.
    pub trip: TripStats,
    /// Those of the fuel.
    pub fuel: FuelStats,
    /// Those of the air.
    pub other: OtherStats,
    /// The cursor, while it is on.
    pub cursor: Option<Cursor>,
    /// The waypoints with the name that was entered, while the crew has to choose one of them.
    pub duplicates: Option<Duplicates>,
    /// The way from the aircraft to the one of them that is highlighted.
    pub way: Placed<Ahead>,
}
