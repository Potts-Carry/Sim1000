// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What is known at one moment, as far as a line of the log has it.

use avionics_base::readings::{AirData, Attitude, Bearing, Position, Radio, Readings, UnitKind};
use avionics_base::time::Time;

use super::Local;
use crate::engine_strip::{Counted, EngineStrip};
use crate::flight_plan::Glidepath;
use crate::flight_plan::reckoned::Whereabouts;
use crate::glideslope::{self, Glideslope};
use crate::navigation_source::{Course, Deviation, Source};
use crate::navigation_status::{Ahead, NavigationStatus};
use crate::reach;
use crate::setup::North;
use crate::unit::{attitude, nose, told, true_airspeed};
use crate::wind_box::{Flown, Wind};

/// All of it. Every direction counts from magnetic north, whatever north the displays show.
pub(super) struct Moment<'a> {
    pub(super) counted: &'a Counted,
    now: Time,
    readings: &'a Readings<'a>,
    pub(super) local: Local,
    pub(super) air: AirData,
    pub(super) attitude: Attitude,
    pub(super) heading: Option<Bearing>,
    pub(super) position: Position,
    /// What is only reckoned is no record of where the aircraft was, so it is not here.
    pub(super) ground: Whereabouts,
    pub(super) course: Course,
    glideslope: Option<Glideslope>,
    glidepath: Option<Glidepath>,
    pub(super) ahead: Ahead,
    pub(super) wind: Option<Wind>,
}

impl<'a> Moment<'a> {
    pub(super) fn new(now: Time, readings: &'a Readings<'a>, counted: &'a Counted) -> Self {
        let air = told(readings.air, UnitKind::AirData, 1, now);
        let nose = nose(readings, now).magnetic;
        let plan = &counted.plan;
        let found = plan.whereabouts(now, readings);
        let ground = found.measured().unwrap_or_default();
        let flown = Flown {
            heading: nose,
            true_airspeed: true_airspeed(&air),
            track: ground.track_shown(),
            ground_speed: ground.ground_speed,
        };
        let courses = &counted.instruments.courses;
        let course = match courses.source() {
            Source::Satellites => {
                let course = plan.course_from(&found, North::Magnetic);
                course.and_then(|course| course.measured())
            }
            Source::Radio(_) => Some(courses.shown(now, readings)),
        };
        let glidepath = match courses.source() {
            Source::Satellites => {
                let altitude = counted.altitude_above_sea(now, readings);
                plan.glidepath(now, readings, altitude, &counted.augmentation)
            }
            Source::Radio(_) => None,
        };
        // Without a leg the pointer stands to the north, and nobody has selected that.
        let course = course.unwrap_or_else(|| Course {
            degrees: None,
            ..Course::without_a_leg()
        });
        let status = NavigationStatus::of(plan, &found, North::Magnetic);
        Self {
            counted,
            now,
            readings,
            local: Local::told(now, readings, counted),
            air,
            attitude: attitude(readings, now),
            heading: nose.valid(),
            position: told(readings.position, UnitKind::SatelliteReceiver, 1, now),
            ground,
            glideslope: glideslope::beside(&course, courses.signal(now, readings), nose),
            glidepath,
            course,
            ahead: status.ahead.measured().unwrap_or_default(),
            wind: flown.wind(),
        }
    }

    pub(super) const fn strip(&self) -> &EngineStrip {
        self.counted.strip.shown()
    }

    /// Radio `number` of this `kind`, as far as it is reached.
    pub(super) fn radio(&self, kind: UnitKind, number: u8) -> Radio {
        reach::radio(self.readings, kind, number, self.now)
    }

    /// How far the bar of the course stands to the right.
    pub(super) fn across(&self) -> Option<f64> {
        Some(match self.course.deviation? {
            Deviation::Right(dots) => dots,
            Deviation::AtStop { right } => at_stop(right),
        })
    }

    /// How far the glideslope or the path of an approach by satellite, or without them the way down of the plan, lies
    /// above the aircraft.
    pub(super) fn above(&self) -> Option<f64> {
        match self.glidepath {
            Some(Glidepath::Guides(lies)) => return Some(lies.above.clamp(-1.0, 1.0)),
            Some(Glidepath::Missing) => return None,
            Some(Glidepath::Preview(_)) | None => {}
        }
        Some(match self.glideslope {
            Some(Glideslope::Above(dots)) => dots,
            Some(Glideslope::AtStop { above }) => at_stop(above),
            Some(Glideslope::Missing) => return None,
            None => self.counted.vertical.shown()?.line?.above.clamp(-1.0, 1.0),
        })
    }
}

/// The deflection of one that is at its stop on this side. How far it would be beyond it nobody knows, so it is the
/// full one. Basis: assumed.
const fn at_stop(is_positive: bool) -> f64 {
    if is_positive { 1.0 } else { -1.0 }
}
