// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The course of the source, as the autopilot reads it.

use avionics_afcs::inputs::{Course, GlideSlope, Guide};
use avionics_base::readings::NavSignal;

use super::Flying;
use crate::deck::Given;
use crate::glideslope::{self, Glideslope};
use crate::navigation_source::{Course as Shown, Deviation, Source};
use crate::radios::Which;
use crate::setup::North;
use crate::unit::has_broken;
use crate::unit::nose;

/// The angle of a localizer from its middle to the second dot, degrees. Basis: assumed, AFC-399.
const HALF_BEAM_DEG: f64 = 2.5;
/// So far away a station counts that tells no distance and whose place is not known, nautical miles: a localizer, and
/// an omnidirectional range. Basis: assumed, AFC-399.
const LOCALIZER_NM: f64 = 5.0;
const RANGE_NM: f64 = 10.0;

/// Where the bar of the course stands. At its stop the receiver measures no further, and that is the end of the scale
/// or beyond.
fn needle(deviation: Option<Deviation>) -> Option<f64> {
    deviation.map(|deviation| match deviation {
        Deviation::Right(by) => by,
        Deviation::AtStop { right: true } => 1.0,
        Deviation::AtStop { right: false } => -1.0,
    })
}

impl Flying<'_> {
    pub(super) fn course(&self) -> Option<Course> {
        match self.counted.instruments.source() {
            Source::Satellites => self.along_the_plan(),
            Source::Radio(which) => self.by_radio(which),
        }
    }

    /// The course as the crew sees it, but always from magnetic north.
    pub(super) fn of_the_plan(&self) -> Option<Shown> {
        let Given { now, readings, .. } = self.given;
        let plan = &self.counted.plan;
        let ground = plan.whereabouts(now, readings);
        let course = plan.course_from(&ground, North::Magnetic)?;
        Some(course.either())
    }

    fn along_the_plan(&self) -> Option<Course> {
        let shown = self.of_the_plan()?;
        let needle = needle(shown.deviation);
        Some(Course {
            guide: Guide::Gps,
            course_deg: f64::from(shown.degrees?),
            needle,
            beside_nm: shown.across_nm.filter(|_| needle.is_some()),
            station_nm: None,
            is_heading: shown.is_heading,
            barred: None,
            glide_slope: None,
        })
    }

    fn by_radio(&self, which: Which) -> Option<Course> {
        let Given { now, readings, .. } = self.given;
        let courses = &self.counted.instruments.courses;
        let mut shown = courses.shown(now, readings);
        let mut signal = courses.signal(now, readings);
        if let Some(khz) = self.tuning.goes_to(which) {
            // What it still hears is the station before.
            shown.retune(khz);
            signal = None;
        }
        let course_deg = f64::from(shown.degrees?);
        let needle = needle(shown.deviation);
        let station_nm = signal.and_then(|_| self.station_nm(which));
        let beside_nm = needle.and_then(|needle| {
            if shown.is_localizer {
                let away_nm = station_nm.unwrap_or(LOCALIZER_NM);
                return Some(-needle * HALF_BEAM_DEG.to_radians() * away_nm);
            }
            // The needle is at its stop ten degrees beside the course, and the radial goes all the way round.
            let radial = signal?.radial.valid()?;
            let off = (radial.0 - course_deg).to_radians();
            Some(libm::sin(off) * station_nm.unwrap_or(RANGE_NM))
        });
        let glide_slope = signal.and_then(|signal| self.glide_slope(&shown, signal, which));
        Some(Course {
            guide: if shown.is_localizer {
                Guide::Localizer
            } else {
                Guide::Vor
            },
            course_deg,
            needle,
            beside_nm,
            station_nm,
            is_heading: false,
            barred: None,
            glide_slope,
        })
    }

    /// The glideslope, where there is a scale for it.
    fn glide_slope(&self, shown: &Shown, signal: NavSignal, which: Which) -> Option<GlideSlope> {
        let Given { now, readings, .. } = self.given;
        let heading = nose(readings, now).magnetic;
        let up = match glideslope::beside(shown, Some(signal), heading)? {
            Glideslope::Above(up) => up,
            Glideslope::AtStop { above: true } => 1.0,
            Glideslope::AtStop { above: false } => -1.0,
            Glideslope::Missing => return None,
        };
        let plan = &self.counted.plan;
        let at = plan.whereabouts(now, readings).either().at;
        let [runway_nm, angle_deg] = if plan.hears_it(which, now, readings) {
            plan.slope_to_the_runway(at)
        } else {
            [None; 2]
        };
        Some(GlideSlope {
            up,
            runway_nm,
            angle_deg,
        })
    }

    /// How far away the station of this radio is: by the place that is known of it, or by what a unit measures on its
    /// frequency.
    fn station_nm(&self, which: Which) -> Option<f64> {
        let Given { now, readings, .. } = self.given;
        let plan = &self.counted.plan;
        let at = plan.whereabouts(now, readings).either().at;
        let place = self.stations.of(which, now, readings);
        let place = place.or_else(|| plan.its_station(which, now, readings));
        let apart = at.zip(place).map(|(at, there)| at.distance_nm(there));
        apart.or_else(|| self.measured_nm(which))
    }

    fn measured_nm(&self, which: Which) -> Option<f64> {
        let Given { now, readings, .. } = self.given;
        let tuned = self.counted.instruments.courses.signal(now, readings)?.khz;
        let tuned = self.tuning.goes_to(which).is_none().then_some(tuned)?;
        let khz = tuned.valid()?.0;
        let mut units = readings.dmes.iter().filter_map(|told| {
            let unit = told.from().unit();
            (!has_broken(readings, unit.kind, unit.number, now)).then(|| told.read_at(now))
        });
        let its = units.find(|dme| {
            let is_it = |its: f64| (its - khz).abs() < 1.0;
            dme.is_on.known() == Some(true)
                && dme.is_heard.known() == Some(true)
                && dme.khz.valid().is_some_and(|its| is_it(its.0))
        })?;
        Some(its.distance.valid()?.0)
    }
}
