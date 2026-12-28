// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The final course of an approach by satellite: where the approach begins, and how its scale narrows to the
//! runway, as in 02177-03b#fig-2-27 and #fig-2-28.
//!
//! Not here yet: a receiver that does not reach the published level, and that the scale differs with vectors
//! to the final course, of which the guide does not say how.

use avionics_base::earth::{FEET_PER_NM, LatLon, wrap_180};
use avionics_base::memory::Ident;
use avionics_base::navdata::{ApproachGuidance, FixRole, NavDb, PathPoint, ProcedureKind};
use avionics_plan::{PlanLeg, ProcedureName, Revision};

use super::phases::{REACH, WIDE_NM};
use super::{FlightPlan, Navigation};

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
    const fn of(guidance: ApproachGuidance) -> Option<Self> {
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
    /// The final fix, or without one the missed approach point.
    fix: LatLon,
    course_deg: f64,
    /// The way from there to the threshold.
    length_nm: f64,
    beam: Beam,
}

impl FinalCourse {
    /// Without a path point the threshold is taken to be at the missed approach point. Basis: assumed.
    fn of(navigation: &Navigation, point: Option<&PathPoint>) -> Option<Self> {
        let plan = navigation.plan();
        let find = |role| {
            let mut legs = plan.legs().iter().zip(plan.figures());
            legs.find(|(leg, _)| leg.role() == role)
        };
        let (last, figures) = find(FixRole::MissedApproachPoint)?;
        let threshold = point.map_or_else(|| last.known_end(), |point| Some(point.threshold))?;
        let fix = find(FixRole::Final).and_then(|(leg, _)| leg.known_end());
        let course_deg = match fix {
            Some(fix) => fix.course_deg(threshold),
            None => figures.course_deg?,
        };
        let fix = fix.or_else(|| last.known_end())?;
        Some(Self {
            fix,
            course_deg,
            length_nm: threshold.about(fix, course_deg).along_nm,
            beam: point.map_or(Beam::WITHOUT_WIDTH, Beam::of),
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

/// What is kept of the approach in the plan.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct OnApproach {
    /// Which one it is, by its airport and its name.
    of: Option<(Ident, ProcedureName)>,
    /// What the database has of its last path.
    point: Option<PathPoint>,
    /// The leg to the final fix on which it has begun, by the state of the navigation. It goes on there also
    /// where the bearing to the fix turns away close beside it: PFD-266.
    begun: Option<Revision>,
}

impl OnApproach {
    pub(super) const NONE: Self = Self {
        of: None,
        point: None,
        begun: None,
    };
}

impl FlightPlan {
    /// Takes over what the database has of the approach in the plan, once for each. While that cannot be read it
    /// is asked again.
    pub(super) fn follow_approach(&mut self, database: &dyn NavDb) {
        let plan = self.navigation.plan();
        let loaded = plan.procedure(ProcedureKind::Approach);
        let loaded = loaded.map(|loaded| (loaded.airport, loaded.key));
        if self.approach.of == loaded {
            return;
        }
        self.approach = OnApproach::NONE;
        let point = loaded.map(|(airport, key)| database.path_point(&airport, &key));
        if let Some(Ok(point)) = point {
            // One without a width guides nowhere.
            let point = point.filter(|point| point.half_width_ft > 0.0);
            self.approach.of = loaded;
            self.approach.point = point;
        }
    }

    /// The level of the approach in the plan, and its final course.
    pub(super) fn final_course(&self) -> Option<(Approach, FinalCourse)> {
        let plan = self.navigation.plan();
        let loaded = plan.procedure(ProcedureKind::Approach)?;
        let level = Approach::of(loaded.guidance)?;
        let is_its_own = self.approach.of == Some((loaded.airport, loaded.key));
        let point = self.approach.point.as_ref();
        let point = point.filter(|_| is_its_own && level.has_course_width());
        Some((level, FinalCourse::of(&self.navigation, point)?))
    }

    /// The approach on which the aircraft is `at` this place near the final fix or behind it. None where it does
    /// not fly towards that, and has not done so on this leg.
    pub(super) fn approach_at(&self, at: LatLon, track_deg: Option<f64>) -> Option<Approach> {
        let (level, course) = self.final_course()?;
        let has_begun = !self.leads_to_final_fix()
            || self.approach.begun == Some(self.navigation.revision())
            || track_deg.is_some_and(|track| course.leads(at, track));
        has_begun.then_some(level)
    }

    /// Keeps in mind whether the approach has begun.
    pub(super) fn begin_approach(&mut self, is_flown: bool) {
        let is_kept = is_flown && self.leads_to_final_fix();
        self.approach.begun = is_kept.then(|| self.navigation.revision());
    }

    fn leads_to_final_fix(&self) -> bool {
        let leg = self.navigation.active().map(|active| active.leg());
        leg.map(PlanLeg::role) == Some(FixRole::Final)
    }
}
