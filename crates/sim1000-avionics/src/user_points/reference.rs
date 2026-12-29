// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! From what the place of a waypoint of the crew follows.
//!
//! A radial counts from the magnetic north at the waypoint from which it leads, whichever north the displays go by.
//!
//! Not here yet: the north for which a station was set up. No database tells it, and that of the place stands in.

use avionics_base::earth::{LatLon, wrap_180, wrap_360};
use avionics_base::memory::Ident;
use avionics_base::navdata::{NavDb, PointKind};

use super::Comment;
use crate::flight_plan::Variation;
use crate::waypoint::Waypoint;
use crate::waypoint_page::reference;

/// How far a waypoint can be from its reference, in tenths of a nautical mile: as far as the box has figures for.
/// Basis: assumed.
pub const FARTHEST: u16 = 9_999;
/// Two radials that meet at a smaller angle make no place, degrees. At this one a tenth of a degree in one of them
/// already moves the place by a tenth of the way to it. Basis: assumed.
const LEAST_ANGLE: f64 = 1.0;
/// Tenths of a degree in a circle.
const CIRCLE: u16 = 3_600;

/// By what the crew says where a waypoint is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReferenceKind {
    /// By a radial of each of two waypoints.
    Radials,
    /// By a radial of one waypoint and the distance from there.
    Distance,
    /// By its latitude and its longitude.
    Place,
}

/// A radial of a waypoint. It keeps where that is, so that another radial of it can be chosen also when no database
/// has it any more.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Radial {
    /// The name of the waypoint from which it leads.
    pub ident: Ident,
    /// What that is.
    pub kind: PointKind,
    /// Where that is.
    pub at: LatLon,
    /// Tenths of a degree from magnetic north, fewer than a circle has.
    pub tenths: u16,
}

/// The reference of a waypoint.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Reference {
    /// It lies on this radial, so many tenths of a nautical mile away. None: no waypoint was known from which to tell
    /// it.
    Distance(Option<(Radial, u16)>),
    /// It lies where these two meet.
    Radials([Radial; 2]),
    /// It has none, and its latitude and its longitude were entered.
    Place,
}

/// Why no place follows from a reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NoPlace {
    /// Nobody knows where magnetic north is at one of its waypoints.
    NoVariation,
    /// The radials do not meet, or too far away, or they run along each other.
    NoCrossing,
}

impl Radial {
    /// That of `from` on which `at` lies. None where nobody knows magnetic north.
    pub(crate) fn through(from: &Waypoint, at: LatLon, variation: Variation) -> Option<Self> {
        let east = (variation.0)(from.at)?;
        let degrees = wrap_360(from.at.course_deg(at) - east);
        Some(Self {
            ident: from.ident,
            kind: from.kind,
            at: from.at,
            tenths: tenths(degrees)?.checked_rem(CIRCLE)?,
        })
    }

    /// The same waypoint with another radial, in tenths of a degree up to a full circle. None: there is no such one.
    pub(crate) fn turned_to(self, tenths: u16) -> Option<Self> {
        let tenths = (tenths <= CIRCLE).then(|| tenths.checked_rem(CIRCLE))??;
        Some(Self { tenths, ..self })
    }

    /// Tenths of a degree as they are written: north is 360 degrees.
    #[must_use]
    pub const fn written_tenths(&self) -> u16 {
        if self.tenths == 0 {
            CIRCLE
        } else {
            self.tenths
        }
    }

    /// How far its waypoint is from `at`, in tenths of a nautical mile. None: farther than a reference can be.
    pub(crate) fn far_from(&self, at: LatLon) -> Option<u16> {
        tenths(self.at.distance_nm(at)).filter(|tenths| *tenths <= FARTHEST)
    }

    /// The true course on which it leaves its waypoint.
    fn course_deg(&self, variation: Variation) -> Result<f64, NoPlace> {
        let east = (variation.0)(self.at).ok_or(NoPlace::NoVariation)?;
        Ok(f64::from(self.tenths) / 10.0 + east)
    }
}

/// The nearest VOR as the reference of a waypoint `at` this place, and how far that is.
pub(crate) fn nearest(
    at: LatLon,
    database: &dyn NavDb,
    variation: Variation,
) -> Option<(Radial, u16)> {
    let vor = reference(at, database, variation).ok()??;
    let radial = Radial::through(&vor.waypoint, at, variation)?;
    Some((radial, radial.far_from(at)?))
}

impl Reference {
    /// Which kind it is.
    #[must_use]
    pub const fn kind(&self) -> ReferenceKind {
        match self {
            Self::Distance(_) => ReferenceKind::Distance,
            Self::Radials(_) => ReferenceKind::Radials,
            Self::Place => ReferenceKind::Place,
        }
    }

    /// What the system writes about a waypoint with it, as in 02177-03b#fig-5-34: the name, the radial in whole degrees
    /// and the distance in whole nautical miles. That two radials are written likewise is assumed. Without a reference
    /// it is empty.
    pub(crate) fn comment(&self) -> Comment {
        let whole = |tenths: u16| tenths.saturating_add(5) / 10;
        // North is 360 also when it is a little to the east of it.
        let degrees = |from: &Radial| match whole(from.tenths) {
            0 => CIRCLE / 10,
            degrees => degrees,
        };
        let text = match self {
            Self::Distance(Some((from, far))) => {
                let (degrees, far) = (degrees(from), whole(*far));
                Comment::written(format_args!("{}{degrees:03} / {far}", from.ident))
            }
            Self::Radials([one, other]) => Comment::written(format_args!(
                "{}{:03} / {}{:03}",
                one.ident,
                degrees(one),
                other.ident,
                degrees(other)
            )),
            Self::Distance(None) | Self::Place => Ok(Comment::EMPTY),
        };
        text.unwrap_or_default()
    }

    /// The place that follows from it. None: it says nothing of that.
    pub(crate) fn place(&self, variation: Variation) -> Result<Option<LatLon>, NoPlace> {
        match self {
            Self::Distance(Some((from, far))) => {
                let course = from.course_deg(variation)?;
                Ok(Some(from.at.moved(course, f64::from(*far) / 10.0)))
            }
            Self::Radials([one, other]) => {
                let courses = [one.course_deg(variation)?, other.course_deg(variation)?];
                crossing([one, other], courses)
                    .map(Some)
                    .ok_or(NoPlace::NoCrossing)
            }
            Self::Distance(None) | Self::Place => Ok(None),
        }
    }
}

/// Where two radials with these true courses meet.
fn crossing([one, other]: [&Radial; 2], [course, other_course]: [f64; 2]) -> Option<LatLon> {
    let at = one.at.crossing(course, other.at, other_course)?;
    let is_near = [one, other].iter().all(|from| from.far_from(at).is_some());
    let [back, other_back] = [one, other].map(|from| at.course_deg(from.at));
    let angle = wrap_180(back - other_back).abs();
    let is_wide = (LEAST_ANGLE..=180.0 - LEAST_ANGLE).contains(&angle);
    (is_near && is_wide).then_some(at)
}

/// So many tenths, rounded. None where they are no number that the box can have.
fn tenths(value: f64) -> Option<u16> {
    let tenths = libm::round(value * 10.0);
    (0.0..=f64::from(u16::MAX))
        .contains(&tenths)
        .then_some(tenths as u16)
}

#[cfg(test)]
mod tests;
