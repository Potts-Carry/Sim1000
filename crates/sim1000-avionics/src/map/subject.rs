// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What a map is about, and a way on it that the crew only looks at.

use core::time::Duration;

use avionics_base::earth::LatLon;
use avionics_base::legs::Pace;
use avionics_base::memory::Ident;
use avionics_base::navdata::ProcedureKind;
use avionics_base::time::Time;
use avionics_plan::PlanLeg;

use super::{Mark, Route};
use crate::procedure_loading::Selection;

/// The database is asked again for a way that it could not tell after this time.
const AGAIN: Duration = Duration::from_secs(10);

/// How much of the screen a map has, by what else is there: requirement MAP-039.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Room {
    /// All of the page.
    #[default]
    Whole,
    /// What a column of boxes leaves.
    BesideColumn,
    /// What the list of a flight plan leaves.
    BesidePlan,
    /// The lower left corner of the flight display.
    Inset,
    /// Its lower right corner, where the engine strip has the left side.
    InsetAtRight,
    /// The card of the compass, on which the nose is up.
    Compass,
}

/// What a map is about.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Subject {
    /// The aircraft, which is in the middle of it.
    #[default]
    Aircraft,
    /// The aircraft, with a line from it to this waypoint.
    Nearest(Mark),
    /// This waypoint, which is in the middle of it.
    Waypoint(Mark),
    /// The way that the crew looks at, instead of the flight plan. This is in the middle of it.
    Preview(LatLon),
}

impl Subject {
    /// What is in the middle of the map when that is not the aircraft.
    #[must_use]
    pub fn middle(&self) -> Option<LatLon> {
        match self {
            Self::Aircraft | Self::Nearest(_) => None,
            Self::Waypoint(mark) => Some(mark.at.place()),
            Self::Preview(at) => Some(*at),
        }
    }

    /// The waypoint that it is about.
    #[must_use]
    pub const fn mark(&self) -> Option<&Mark> {
        match self {
            Self::Nearest(mark) | Self::Waypoint(mark) => Some(mark),
            Self::Aircraft | Self::Preview(_) => None,
        }
    }
}

/// Which way the crew looks at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Viewed {
    /// The stored flight plan at this place, after so many changes of all of them.
    Stored { place: usize, changes: u32 },
    /// The one that was opened with this number, after so many changes of it.
    Opened { number: u32, changes: u32 },
    /// A procedure of this airport.
    Procedure(ProcedureKind, Ident, Selection),
}

/// A way that the crew looks at and nobody flies.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Preview {
    /// How it lies on the map.
    pub route: Route,
    /// Which it is, whether its missed approach was to be seen, and when it was drawn.
    drawn: Option<(Viewed, bool, Time)>,
}

impl Preview {
    /// There is none.
    pub const NONE: Self = Self {
        route: Route::NONE,
        drawn: None,
    };

    /// Whether this one has to be drawn: another one was, or none because the database could not tell it.
    pub(crate) fn is_due(&self, now: Time, viewed: Viewed, shows_missed: bool) -> bool {
        self.drawn.is_none_or(|(of, missed, when)| {
            let passed = now.since(when);
            let is_old = passed.is_none_or(|passed| passed >= AGAIN);
            (of, missed) != (viewed, shows_missed) || is_old && self.middle().is_none()
        })
    }

    /// Begins to draw this one. Until its legs are there nothing is.
    pub(crate) fn begin(&mut self, now: Time, viewed: Viewed, shows_missed: bool) {
        self.route.clear();
        self.drawn = Some((viewed, shows_missed, now));
    }

    /// Leaves none.
    pub(crate) fn clear(&mut self) {
        self.route.clear();
        self.drawn = None;
    }

    /// Draws it with these legs.
    pub(crate) fn draw(&mut self, legs: &[PlanLeg], pace: &Pace) {
        let shows_missed = self.drawn.is_some_and(|(_, missed, _)| missed);
        self.route.view(legs, pace, shows_missed);
    }

    /// The middle of its waypoints. None without one.
    pub(crate) fn middle(&self) -> Option<LatLon> {
        self.route.middle()
    }
}
