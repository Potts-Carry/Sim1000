// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Where the aircraft is that flies the plan: by the satellites, or reckoned while they do not tell it.
//!
//! It is reckoned only enroute, as 02177-03b#s5-8-dead-reckoning says, and only along an active leg. That
//! second condition is assumed: 02177-03b#tab-2-4 has the reckoned place for navigation and for going from leg
//! to leg, and neither is there without one. In every other phase the place is lost with the satellites.
//!
//! Not here yet: the oceanic phase, in which it is reckoned too.

use avionics_base::earth::{LatLon, wrap_360};
use avionics_base::readings::{
    Bearing, Degrees, Knots, Quantity, Range, Reading, Readings, UnitKind,
};
use avionics_base::time::Time;
use avionics_plan::Here;

use super::{FlightPlan, Phase};
use crate::dead_reckoning::{Motion, Placed};
use crate::navigation_source::Course;
use crate::setup::North;
use crate::unit::{magnetic, told, true_airspeed, variation};
use crate::user_page::here;

/// Every direction there is.
const ROUND: Option<Range<Bearing>> = Range::new(0.0, 360.0);
/// Magnetic north can lie on any side of true north.
const EITHER_SIDE: Option<Range<Degrees>> = Range::new(-180.0, 180.0);
/// A reckoned speed is no measurement, and any that can be worked out is one. Basis: assumed.
const SPEEDS: Option<Range<Knots>> = Range::new(0.0, 9_999.0);

/// Where the aircraft is, and how it moves over the ground.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Whereabouts {
    pub(crate) at: Option<LatLon>,
    /// How far the north from which directions are counted lies to the east of true north there. That is
    /// magnetic north, except where they are shown from the other one.
    pub(crate) east: Reading<Degrees>,
    /// The track from true north.
    pub(crate) track: Reading<Bearing>,
    pub(crate) ground_speed: Reading<Knots>,
}

impl Whereabouts {
    /// By what the first satellite receiver says.
    pub(crate) fn measured(now: Time, readings: &Readings<'_>) -> Self {
        let track = told(readings.track, UnitKind::SatelliteReceiver, 1, now);
        Self {
            at: here(readings, now),
            east: variation(readings, now),
            track: track.true_track,
            ground_speed: track.ground_speed,
        }
    }

    pub(crate) const fn here(&self) -> Here {
        Here { at: self.at }
    }

    /// The same for a display that counts its directions from this north.
    pub(crate) fn seen_from(self, north: North) -> Self {
        Self {
            east: north.east(self.east),
            ..self
        }
    }

    /// The track from the north that is counted from.
    pub(crate) fn track_shown(&self) -> Reading<Bearing> {
        magnetic(self.track, self.east)
    }

    /// The motion over the ground, when it is known whole.
    fn motion(&self) -> Option<Motion> {
        let (to, speed) = (self.track.valid()?, self.ground_speed.valid()?);
        Some(Motion { to, speed })
    }
}

/// How the aircraft moves through the air, where magnetic north lies `east` of true north. An airspeed of zero
/// is what is measured of a wind from behind too, and none to go by: PFD-262.
fn through_air(now: Time, readings: &Readings<'_>, east: Option<Degrees>) -> Option<Motion> {
    let nose = told(readings.heading, UnitKind::Attitude, 1, now).magnetic;
    let air = told(readings.air, UnitKind::AirData, 1, now);
    let speed = true_airspeed(&air).valid().filter(|speed| speed.0 > 0.0)?;
    let to = Bearing(wrap_360(nose.valid()?.0 + east?.0));
    Some(Motion { to, speed })
}

/// This value in the form of one that a unit has told.
fn told_as<Q: Quantity>(value: Option<f64>, range: Option<Range<Q>>) -> Reading<Q> {
    let known = value.zip(range);
    known.map_or_else(Reading::no_data, |(value, range)| {
        Reading::measured(value, range)
    })
}

impl FlightPlan {
    /// Finds where the aircraft is `now`: takes over what is measured, or goes on from there.
    pub(super) fn find(&mut self, now: Time, readings: &Readings<'_>) -> Placed<Whereabouts> {
        let ground = Whereabouts::measured(now, readings);
        if let Some(at) = ground.at {
            let mut messages = readings.position.iter();
            let its = messages.find(|told| {
                let unit = told.from().unit();
                unit.kind == UnitKind::SatelliteReceiver && unit.number == 1
            });
            let when = its.map_or(now, |told| told.at());
            let air = through_air(now, readings, ground.east.valid());
            self.reckoning.measure(when, at, [ground.motion(), air]);
        } else if let Some(last) = self.reckoning.last_at()
            && self.may_reckon(last)
        {
            let east = (self.variation.0)(last).map(Degrees);
            self.reckoning.go_on(now, through_air(now, readings, east));
        } else {
            self.reckoning.forget();
        }
        self.whereabouts(now, readings)
    }

    /// Where the aircraft is `now`, once the plan has followed it there.
    pub(crate) fn whereabouts(&self, now: Time, readings: &Readings<'_>) -> Placed<Whereabouts> {
        let Some((at, motion)) = self.reckoned() else {
            return Placed::Measured(Whereabouts::measured(now, readings));
        };
        Placed::Reckoned(Whereabouts {
            at: Some(at),
            east: told_as((self.variation.0)(at), EITHER_SIDE),
            track: told_as(Some(motion.to.0), ROUND),
            ground_speed: told_as(Some(motion.speed.0), SPEEDS),
        })
    }

    /// Whether the place of the aircraft is only reckoned.
    pub(crate) fn is_reckoning(&self) -> bool {
        self.reckoned().is_some()
    }

    /// Whether the way over the ground tells a wind: it is measured, or reckoned with one that was.
    pub(crate) fn tells_wind(&self) -> bool {
        !self.is_reckoning() || !self.reckoning.is_calm()
    }

    /// Where the aircraft is reckoned to be, and how it moves there. None while that is measured, and where it
    /// may not be reckoned.
    pub(super) fn reckoned(&self) -> Option<(LatLon, Motion)> {
        let reckoned = self.reckoning.reckoned();
        reckoned.filter(|(at, _)| self.may_reckon(*at))
    }

    fn may_reckon(&self, at: LatLon) -> bool {
        self.navigation.active().is_some() && self.phase_at(Some(at), None) == Some(Phase::Enroute)
    }

    /// The course along the active leg from there, as a display shows it that counts from this north. The bar of
    /// a place that was reckoned for too long is gone.
    pub(crate) fn course_from(
        &self,
        ground: &Placed<Whereabouts>,
        north: North,
    ) -> Option<Placed<Course>> {
        let course = ground.map(|ground| ground.seen_from(north));
        let course = course.map(|ground| self.course(ground.at, ground.east.valid(), north));
        let mut course = course.transpose()?;
        if let Placed::Reckoned(course) = &mut course
            && !self.reckoning.guides()
        {
            course.deviation = None;
        }
        Some(course)
    }

    /// Forgets the place, which is one of the flight before.
    pub(crate) const fn new_flight(&mut self) {
        self.reckoning.forget();
    }

    /// Hears that the clock was set.
    pub(crate) const fn hear_clock_set(&mut self) {
        self.reckoning.hear_clock_set();
    }
}
