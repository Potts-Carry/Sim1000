// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The final course of an approach by satellite: where the approach begins, and how its scale narrows to the
//! runway, as in 02177-03b#fig-2-27 and #fig-2-28.
//!
//! Not here yet: that the scale differs with vectors to the final course, of which the guide does not say how.

mod glidepath;
mod progress;
mod service;

use core::time::Duration;

use avionics_base::earth::{FEET_PER_NM, LatLon, wrap_180};
use avionics_base::memory::Ident;
use avionics_base::navdata::{ApproachGuidance, FixRole, NavDb, PathPoint, ProcedureKind};
use avionics_base::time::Time;
use avionics_plan::{LegId, LoadedProcedure, ProcedureName};

use super::localizer::Handover;
use super::phases::{REACH, WIDE_NM};
use super::{FlightPlan, Navigation};
use crate::approach_radio;

use service::Service;

pub use glidepath::{Glidepath, Lies};

/// The level at which satellites guide on an approach.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Approach {
    /// Beside the course alone.
    Lnav,
    /// The same with a path down that is advice.
    LnavPlusV,
    /// To a runway in sight.
    Visual,
    /// With an approved path down.
    LnavVnav,
    /// Beside the course alone, as finely as a localizer.
    Lp,
    /// The same with a path down that is advice.
    LpPlusV,
    /// As finely as a localizer, with an approved path down.
    Lpv,
}

impl Approach {
    /// The one with this guidance. None where it is not by satellite: such an approach has the phase and the
    /// scale near an airport, PFD-266.
    pub(crate) const fn of(guidance: ApproachGuidance) -> Option<Self> {
        Some(match guidance {
            ApproachGuidance::Lnav => Self::Lnav,
            ApproachGuidance::LnavPlusV => Self::LnavPlusV,
            ApproachGuidance::Visual => Self::Visual,
            ApproachGuidance::LnavVnav => Self::LnavVnav,
            ApproachGuidance::Lp => Self::Lp,
            ApproachGuidance::LpPlusV => Self::LpPlusV,
            ApproachGuidance::Lpv => Self::Lpv,
            ApproachGuidance::Ils
            | ApproachGuidance::Localizer
            | ApproachGuidance::Vor
            | ApproachGuidance::Ndb => return None,
        })
    }

    /// Satellites lead it down to the runway too.
    pub(super) const fn has_path_down(self) -> bool {
        match self {
            Self::LnavPlusV | Self::LnavVnav | Self::LpPlusV | Self::Lpv => true,
            Self::Lnav | Self::Visual | Self::Lp => false,
        }
    }

    /// It has a path down on the scale beside the altitude. That to a runway in sight is worked out here, and no
    /// procedure prescribes it: PFD-301.
    const fn has_glidepath(self) -> bool {
        self.has_path_down() || matches!(self, Self::Visual)
    }

    /// The database has the width of its course.
    const fn has_course_width(self) -> bool {
        match self {
            Self::LnavVnav | Self::Lp | Self::LpPlusV | Self::Lpv => true,
            Self::Lnav | Self::LnavPlusV | Self::Visual => false,
        }
    }
}

/// The deviation at the second dot beside the threshold where the database has none, feet.
const HALF_WIDTH_FT: f64 = 350.0;
/// The tangent of the angle at which the scale opens there, two degrees. Basis: assumed, PFD-266.
const OPENS: f64 = 0.034_920_769_491_747_73;
/// It is not wider than this there, nautical miles.
const NARROW_NM: f64 = 0.3;
/// The angle of a course with a width begins so far behind the far end of its line, feet, as if an antenna
/// stood there. Basis: assumed, PFD-266.
const ANTENNA_FT: f64 = 1_000.0;
/// The track and the bearing to the final fix differ from the final course by so many degrees at most where
/// the approach begins.
const TOWARDS_DEG: f64 = 45.0;
/// So long a database that could not tell the last path is left alone. Basis: assumed.
const AGAIN: Duration = Duration::from_secs(1);

/// How wide the scale is before the threshold and behind it. All of it in nautical miles.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Beam {
    /// The deviation at the second dot beside the threshold, and behind it.
    half: f64,
    /// So far behind the threshold is the point from which the angle opens.
    apex: f64,
    /// The widest that it gets.
    widest: f64,
    /// So far behind the threshold it ends, and the narrow scale of a procedure follows.
    ends: Option<f64>,
}

impl Beam {
    const WITHOUT_WIDTH: Self = Self {
        half: HALF_WIDTH_FT / FEET_PER_NM,
        apex: HALF_WIDTH_FT / OPENS / FEET_PER_NM,
        widest: NARROW_NM,
        ends: None,
    };

    fn of(point: &PathPoint) -> Self {
        let line = point.threshold.distance_nm(point.beyond);
        Self {
            half: point.half_width_ft / FEET_PER_NM,
            apex: line + ANTENNA_FT / FEET_PER_NM,
            widest: WIDE_NM,
            ends: Some(line),
        }
    }

    /// The deviation at the second dot so far before the threshold.
    fn full_nm(&self, before: f64) -> f64 {
        if self.ends.is_some_and(|ends| -before > ends) {
            return NARROW_NM;
        }
        let opened = self.half * (before + self.apex) / self.apex;
        opened.min(self.widest).max(self.half)
    }
}

/// The line down which the approach is flown.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct FinalCourse {
    /// The final fix, or without one the missed approach point or the threshold, whichever comes first.
    fix: LatLon,
    course_deg: f64,
    /// The way from there to the threshold.
    length_nm: f64,
    /// The way from there to the missed approach point. Nothing with a final fix.
    begins_early_nm: f64,
    beam: Beam,
}

impl FinalCourse {
    /// Where the `threshold` is not known it is taken to be at the missed approach point. Basis: assumed,
    /// PFD-290.
    fn of(navigation: &Navigation, threshold: Option<LatLon>, beam: Beam) -> Option<Self> {
        let plan = navigation.plan();
        let find = |role| {
            let mut legs = plan.legs().iter().zip(plan.figures());
            legs.find(|(leg, _)| leg.role() == role)
        };
        let (last, figures) = find(FixRole::MissedApproachPoint)?;
        let (end, course_deg) = (last.known_end()?, figures.course_deg?);
        let threshold = threshold.unwrap_or(end);
        let fix = find(FixRole::Final).and_then(|(leg, _)| leg.known_end());
        // At an end behind the threshold the scale would become narrow too late.
        let first = || {
            let along = threshold.about(end, course_deg).along_nm.min(0.0);
            (end.moved(course_deg, along), -along)
        };
        let (fix, begins_early_nm) = fix.map_or_else(first, |fix| (fix, 0.0));
        Some(Self {
            fix,
            course_deg,
            length_nm: threshold.about(fix, course_deg).along_nm,
            begins_early_nm,
            beam,
        })
    }

    /// Whether an aircraft `at` this place on this track flies along it to the final fix.
    fn leads(&self, at: LatLon, track_deg: f64) -> bool {
        let bearing_deg = at.course_deg(self.fix);
        [track_deg, bearing_deg]
            .into_iter()
            .all(|deg| wrap_180(deg - self.course_deg).abs() <= TOWARDS_DEG)
    }

    /// The deviation at the second dot for an aircraft `at` this place, nautical miles. Before the final fix it
    /// goes over evenly from that near an airport.
    pub(super) fn full_nm(&self, at: LatLon) -> f64 {
        let along = at.about(self.fix, self.course_deg).along_nm;
        if along >= 0.0 {
            return self.beam.full_nm(self.length_nm - along);
        }
        let at_fix = self.beam.full_nm(self.length_nm);
        let part = (-along / REACH.approach_nm).min(1.0);
        at_fix + (WIDE_NM - at_fix) * part
    }
}

/// What the database has of the last path of an approach.
#[derive(Debug, Clone, Copy, PartialEq)]
struct LastPath {
    point: Option<PathPoint>,
    /// The threshold of the runway.
    threshold: Option<LatLon>,
    /// How high above the sea that is, feet, where the database has the runway for it.
    elevation_ft: Option<f64>,
    /// The frequency of the station by which it is flown, in kilohertz.
    station_khz: Option<u32>,
    /// Where that stands.
    station_at: Option<LatLon>,
    /// When it could not tell the one or the other.
    failed: Option<Time>,
}

impl LastPath {
    const NONE: Self = Self {
        point: None,
        threshold: None,
        elevation_ft: None,
        station_khz: None,
        station_at: None,
        failed: None,
    };

    fn ask(loaded: &LoadedProcedure, database: &dyn NavDb, now: Time) -> Self {
        let station = approach_radio::station(database, &loaded.airport, &loaded.key);
        let told = database.path_point(&loaded.airport, &loaded.key);
        let mut is_told = told.is_ok() && station.is_ok();
        // One without a width guides nowhere.
        let point = told
            .ok()
            .flatten()
            .filter(|point| point.half_width_ft > 0.0);
        let mut threshold = point.map(|point| point.threshold);
        let mut elevation_ft = None;
        if let (None, Some(runway)) = (threshold, &loaded.runway) {
            let told = database.airport(&loaded.airport, &mut |airport| {
                let mut ends = airport.runways.iter().flat_map(|runway| &runway.ends);
                let end = ends.find(|end| *end.ident == **runway);
                threshold = end.map(|end| end.threshold);
                elevation_ft = end.map(|end| end.elevation_ft);
            });
            is_told = is_told && told.is_ok();
        }
        let station = station.ok().flatten();
        Self {
            point,
            threshold,
            elevation_ft,
            station_khz: station.map(|station| station.khz),
            station_at: station.map(|station| station.at),
            failed: (!is_told).then_some(now),
        }
    }

    /// With what was known `before` where this one does not have it.
    fn or(self, before: Self) -> Self {
        Self {
            point: self.point.or(before.point),
            threshold: self.threshold.or(before.threshold),
            elevation_ft: self.elevation_ft.or(before.elevation_ft),
            station_khz: self.station_khz.or(before.station_khz),
            station_at: self.station_at.or(before.station_at),
            ..self
        }
    }
}

/// What is kept of the approach in the plan.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct OnApproach {
    /// Which one it is, by its airport and its name.
    of: Option<(Ident, ProcedureName)>,
    path: LastPath,
    /// The leg to the final fix on which it has begun. It goes on there also where the bearing to the fix turns
    /// away close beside it, and with another course to that: PFD-266.
    begun: Option<LegId>,
    /// Whether its localizer has been the source on the leg to the final fix.
    pub(super) handover: Handover,
    /// What the satellites still give for it.
    service: Service,
}

impl OnApproach {
    pub(super) const NONE: Self = Self {
        of: None,
        path: LastPath::NONE,
        begun: None,
        handover: Handover::Ahead,
        service: Service::WHOLE,
    };

    /// A hand has activated a leg, on which it has to begin first.
    pub(super) fn begin_anew(&mut self) {
        self.begun = None;
        self.handover = Handover::Ahead;
        self.service = Service::WHOLE;
    }

    /// The frequency of the station by which the approach `loaded` is flown, in kilohertz, where the database tells
    /// it. None while it has not been asked for this one.
    pub(super) fn station_khz(&self, loaded: &LoadedProcedure) -> Option<Option<u32>> {
        self.path_of(loaded).map(|path| path.station_khz)
    }

    /// The last path of the approach `loaded`. That of another one stays until the database is asked for this.
    fn path_of(&self, loaded: &LoadedProcedure) -> Option<&LastPath> {
        (self.of == Some((loaded.airport, loaded.key))).then_some(&self.path)
    }
}

impl FlightPlan {
    /// Takes over what the database has of the approach in the plan, once for each. While it cannot tell all of
    /// that it is asked again.
    pub(super) fn follow_approach(&mut self, now: Time, database: &dyn NavDb) {
        let plan = self.navigation.plan();
        let loaded = plan.procedure(ProcedureKind::Approach);
        let of = loaded.map(|loaded| (loaded.airport, loaded.key));
        let before = (self.approach.of == of).then_some(self.approach.path);
        let is_new = |failed| now.since(failed).is_some_and(|time| time < AGAIN);
        if before.is_some_and(|path| path.failed.is_none_or(is_new)) {
            return;
        }
        let path = loaded.map(|loaded| LastPath::ask(loaded, database, now));
        let path = path.map(|path| path.or(before.unwrap_or(LastPath::NONE)));
        self.approach.path = path.unwrap_or(LastPath::NONE);
        if self.approach.of != of {
            self.approach.service = Service::WHOLE;
        }
        self.approach.of = of;
    }

    /// The level at which the approach in the plan is flown, and its final course.
    pub(super) fn final_course(&self) -> Option<(Approach, FinalCourse)> {
        let plan = self.navigation.plan();
        let loaded = plan.procedure(ProcedureKind::Approach)?;
        let level = self.approach.service.level(self.published()?);
        let kept = self.approach.path_of(loaded);
        let point = kept.and_then(|kept| kept.point.as_ref());
        let point = point.filter(|_| level.has_course_width());
        let beam = point.map_or(Beam::WITHOUT_WIDTH, Beam::of);
        let threshold = kept.and_then(|kept| kept.threshold);
        Some((level, FinalCourse::of(&self.navigation, threshold, beam)?))
    }

    /// So near the final fix the approach begins, nautical miles, or without one so near the missed approach
    /// point: PFD-290.
    pub(super) fn approach_begins_nm(&self) -> f64 {
        let course = self.final_course();
        REACH.approach_nm + course.map_or(0.0, |(_, course)| course.begins_early_nm)
    }

    /// The approach on which the aircraft is `at` this place near the final fix or behind it. None where it does
    /// not fly towards that, and has not done so on this leg.
    pub(super) fn approach_at(&self, at: LatLon, track_deg: Option<f64>) -> Option<Approach> {
        let (level, course) = self.final_course()?;
        let has_begun = self.leg_to_final_fix().is_none_or(|leg| {
            self.approach.begun == Some(leg)
                || track_deg.is_some_and(|track| course.leads(at, track))
        });
        has_begun.then_some(level)
    }

    /// Keeps in mind whether the approach has begun.
    pub(super) fn begin_approach(&mut self, is_flown: bool) {
        self.approach.begun = self.leg_to_final_fix().filter(|_| is_flown);
    }

    /// Whether the name of its level is amber, and whether the bar of the course is there.
    pub(super) const fn stands(&self) -> (bool, bool) {
        let service = &self.approach.service;
        (service.is_doubtful(), service.has_bar)
    }

    /// The leg to the final fix, while that is the one that is flown.
    pub(super) fn leg_to_final_fix(&self) -> Option<LegId> {
        let leg = self.navigation.active()?.leg();
        (leg.role() == FixRole::Final).then(|| leg.id())
    }
}
