// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The map of the page `Map - Navigation Map`: how far it reaches, where the aircraft is on it, and the
//! flight plan. North is always up, as in a unit whose settings nobody has changed.
//!
//! Not here yet: the ground and all that needs navigation data; the other orientations; the pointer; the
//! track vector, the wind and the fuel range; the levels of detail; and the turns and arcs of the legs, which
//! are straight here.

use avionics_base::earth::{LatLon, wrap_360};
use avionics_base::memory::Ident;
use avionics_base::navdata::PointKind;
use avionics_base::readings::{Readings, UnitKind};
use avionics_base::time::Time;

use crate::flight_plan::{FlightPlan, LEGS};
use crate::unit::{told, variation};
use crate::user_page::here;

/// Feet in a nautical mile.
const FEET_A_MILE: f64 = 1_852.0 / 0.304_8;

/// How far it is from the aircraft to the ring, in the unit in which it is told.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Reach {
    /// Feet.
    Feet(f64),
    /// Nautical miles.
    Miles(f64),
}

impl Reach {
    /// The same in nautical miles.
    #[must_use]
    pub fn nm(self) -> f64 {
        match self {
            Self::Feet(feet) => feet / FEET_A_MILE,
            Self::Miles(nm) => nm,
        }
    }
}

/// The ranges from the smallest to the largest. The guide has their number and both ends, and its table of
/// symbols has 1, 1.5, 2.5, 4, 5, 7.5, 10, 15, 25, 40, 50, 75, 100, 150, 250 and 400 miles. The others are assumed:
/// 400 to 2,500 feet, and 0.5, 0.75, 500 and 750 miles.
///
/// Basis: 190-02177-03 Rev B, pages 151 and 157 to 159.
pub const RANGES: [Reach; 28] = [
    Reach::Feet(250.0),
    Reach::Feet(400.0),
    Reach::Feet(500.0),
    Reach::Feet(750.0),
    Reach::Feet(1_000.0),
    Reach::Feet(1_500.0),
    Reach::Feet(2_500.0),
    Reach::Miles(0.5),
    Reach::Miles(0.75),
    Reach::Miles(1.0),
    Reach::Miles(1.5),
    Reach::Miles(2.5),
    Reach::Miles(4.0),
    Reach::Miles(5.0),
    Reach::Miles(7.5),
    Reach::Miles(10.0),
    Reach::Miles(15.0),
    USUAL,
    Reach::Miles(40.0),
    Reach::Miles(50.0),
    Reach::Miles(75.0),
    Reach::Miles(100.0),
    Reach::Miles(150.0),
    Reach::Miles(250.0),
    Reach::Miles(400.0),
    Reach::Miles(500.0),
    Reach::Miles(750.0),
    Reach::Miles(1_000.0),
];

/// The range of a unit that has just got its power. Basis: assumed.
const USUAL: Reach = Reach::Miles(25.0);

/// A point of the flight plan.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MapPoint {
    /// Where it is.
    pub at: LatLon,
    /// How it is called. A leg can end where no named point is.
    pub ident: Option<Ident>,
    /// It is a waypoint of the crew.
    pub is_of_crew: bool,
    /// A leg leads to it from the point before it. Not where a leg between them ends nobody knows where.
    pub is_joined: bool,
    /// The leg to it is the active one, which begins where [`NavigationMap::flown_from`] says.
    pub is_active: bool,
}

/// What the map shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NavigationMap {
    /// How far it is to the ring.
    pub reach: Reach,
    /// Where the aircraft is. Without that there is no map.
    pub at: Option<LatLon>,
    /// Where its nose points, degrees from true north.
    pub nose_deg: Option<f64>,
    /// The points of the flight plan, in the order of the plan.
    pub points: [Option<MapPoint>; LEGS],
    /// Where the active leg begins, as far as that is known.
    pub flown_from: Option<LatLon>,
}

impl NavigationMap {
    /// The map at `now`, by what the sensors say.
    pub(crate) fn now(plan: &FlightPlan, range: Range, now: Time, readings: &Readings<'_>) -> Self {
        let nose = told(readings.heading, UnitKind::Attitude, 1, now).magnetic;
        let nose = nose.valid().zip(variation(readings, now).valid());
        let navigation = plan.navigation();
        let active = navigation.active();
        let mut points = [None; LEGS];
        let mut has_before = false;
        for (place, leg) in points.iter_mut().zip(navigation.plan().legs()) {
            let end = leg.known_end();
            let point = leg.ends_at();
            *place = end.map(|at| MapPoint {
                at,
                ident: point.map(|point| point.ident),
                is_of_crew: point.is_some_and(|point| point.kind == PointKind::User),
                is_joined: has_before,
                is_active: active.is_some_and(|active| active.leg().id() == leg.id()),
            });
            has_before = end.is_some();
        }
        Self {
            reach: range.reach(),
            at: here(readings, now),
            nose_deg: nose.map(|(nose, east)| wrap_360(nose.0 + east.0)),
            points,
            flown_from: active.and_then(avionics_plan::ActiveLeg::from),
        }
    }
}

/// Which range the crew has chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Range {
    place: usize,
}

impl Default for Range {
    fn default() -> Self {
        let place = RANGES.iter().position(|reach| *reach == USUAL);
        Self {
            place: place.unwrap_or_default(),
        }
    }
}

impl Range {
    fn reach(self) -> Reach {
        RANGES.get(self.place).copied().unwrap_or(USUAL)
    }

    /// Turns the stick by so many clicks, to the right for more. It stops at both ends, which is assumed.
    pub(crate) fn turn(&mut self, clicks: i8) {
        let last = RANGES.len().saturating_sub(1);
        self.place = self.place.saturating_add_signed(clicks.into()).min(last);
    }
}
