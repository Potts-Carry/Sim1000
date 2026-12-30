// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The path down of an approach by satellite, and how far it lies above the aircraft or below it.
//!
//! Where the satellites are not corrected any more the altimeter leads down the same path, once the crew has read that.

use avionics_base::earth::{FEET_PER_NM, LatLon, wrap_180};
use avionics_base::legs::Path;
use avionics_base::navdata::{FixRole, ProcedureKind};
use avionics_base::readings::{Celsius, Feet, Position, Readings, UnitKind};
use avionics_base::time::Time;
use avionics_plan::{ActiveLeg, Distance, Part, PlanLeg};

use super::service::Guide;
use super::{Approach, FinalCourse, FlightPlan, LastPath};
use crate::flight_plan::low_altitude::least_ft;
use crate::integrity::augmentation::Augmentation;
use crate::integrity::is_sure;
use crate::temperature_compensation::true_altitude_ft;
use crate::unit::told;

/// The deviation at the second dot is no more than this, feet.
const MOST_FT: f64 = 492.0;
/// The least of it on an approach as fine as a localizer with an approved path, and on the others.
const LEAST_FINE_FT: f64 = 49.0;
const LEAST_FT: f64 = 148.0;
/// Between those it is this part of the angle of the path. Basis: assumed, PFD-300.
const PART: f64 = 0.25;
/// So far off the path an aircraft may be behind the final fix of an approach with an approved path that is not as
/// fine as a localizer, feet.
const ALLOWED_FT: f64 = 75.0;
/// So high the path leads over the threshold where the database does not say it, feet. Basis: assumed, PFD-300.
const CROSSING_FT: f64 = 50.0;
/// How steeply it leads down to a runway in sight, degrees. Basis: assumed, PFD-301.
const IN_SIGHT_DEG: f64 = 3.0;
/// The path point and the last leg of one approach may differ by so much, feet, and the path may pass the final fix
/// so far off the altitude there. Basis: assumed, PFD-304.
const APART_FT: f64 = 100.0;
const OFF_FIX_FT: f64 = 200.0;
/// A leg that is no longer than this has no course.
const SAME_NM: f64 = 0.01;

/// How the path lies to the aircraft.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lies {
    /// So far above the aircraft. One is the second dot. It is not cut off where the scale ends.
    pub above: f64,
    /// The same in feet.
    pub above_ft: f64,
    /// So far from the path the lines begin that say how far off it the aircraft may be. One is the second dot.
    /// None where there are no such lines.
    pub limits: Option<f64>,
    /// The altimeter leads down it, and not the satellites.
    pub is_by_air: bool,
    /// So far it leads down for each foot along the course.
    pub slope: f64,
}

impl Lies {
    /// Whether the aircraft is farther off the path than it may be.
    #[must_use]
    pub fn is_beyond_limits(&self) -> bool {
        self.limits.is_some() && self.above_ft.abs() > ALLOWED_FT
    }
}

/// The path down as the scale beside the altitude shows it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Glidepath {
    /// It is only shown where it runs: the final fix is not the active waypoint yet.
    Preview(Lies),
    /// It guides.
    Guides(Lies),
    /// It should guide, and there is none.
    Missing,
}

/// A line that leads down over a threshold.
#[derive(Debug, Clone, Copy, PartialEq)]
struct PathDown {
    threshold: LatLon,
    course_deg: f64,
    /// How high above the sea it leads over the threshold, and how high above that.
    over_ft: f64,
    crossing_ft: f64,
    angle_deg: f64,
}

impl PathDown {
    fn slope(&self) -> f64 {
        libm::tan(self.angle_deg.to_radians())
    }

    /// The path of the path point, where that has one.
    fn by_point(kept: &LastPath, course: &FinalCourse) -> Option<Self> {
        let point = kept.point?;
        Some(Self {
            threshold: point.threshold,
            course_deg: course.course_deg,
            over_ft: point.elevation_ft + point.crossing_ft,
            crossing_ft: point.crossing_ft,
            angle_deg: point.angle_deg?,
        })
    }

    /// The path that ends at the altitude of the `last` leg, with the angle that this has.
    fn by_leg(kept: &LastPath, course: &FinalCourse, last: &PlanLeg) -> Option<Self> {
        let end = last.known_end()?;
        let at_end = Self {
            threshold: end,
            course_deg: course.course_deg,
            over_ft: least_ft(last)?,
            crossing_ft: CROSSING_FT,
            angle_deg: -last.leg().angle_deg?,
        };
        // The leg may end before the threshold, or behind it.
        let threshold = kept.threshold.unwrap_or(end);
        Some(Self {
            threshold,
            over_ft: at_end.height_ft(at_end.before_ft(threshold)),
            ..at_end
        })
    }

    /// The path to a runway in sight.
    fn in_sight(kept: &LastPath, course: &FinalCourse) -> Option<Self> {
        Some(Self {
            threshold: kept.threshold?,
            course_deg: course.course_deg,
            over_ft: kept.elevation_ft? + CROSSING_FT,
            crossing_ft: CROSSING_FT,
            angle_deg: IN_SIGHT_DEG,
        })
    }

    /// That of the approach with these legs to its final fix, where it has one, and to its end, which lies so far
    /// `behind_fix` along the legs. The path point counts first. Where the last leg contradicts it, the altitude at the
    /// final fix has to bear out the leg. One that leads too low is none: it could lead into the ground.
    fn of(
        level: Approach,
        kept: &LastPath,
        course: &FinalCourse,
        [fix, last]: [Option<&PlanLeg>; 2],
        behind_fix: Distance,
    ) -> Option<Self> {
        if level == Approach::Visual {
            return Self::in_sight(kept, course);
        }
        let leads = |path: &Self| path.slope() > 0.0 && path.over_ft.is_finite();
        let by_point = Self::by_point(kept, course).filter(leads);
        let by_leg = last.and_then(|last| Self::by_leg(kept, course, last));
        let by_leg = by_leg.filter(leads);
        let apart = by_point.zip(by_leg);
        let apart =
            apart.map(|(point, leg)| leg.height_ft(leg.before_ft(point.threshold)) - point.over_ft);
        let is_one = apart.is_none_or(|apart| apart.abs() <= APART_FT);
        let at_fix = last
            .and_then(PlanLeg::known_end)
            .zip(fix.and_then(least_ft));
        let behind_fix_ft = behind_fix.nm * FEET_PER_NM;
        let over_fix = |path: &Self| {
            at_fix.map(|(end, least)| path.height_ft(path.before_ft(end) + behind_fix_ft) - least)
        };
        if is_one {
            let path = by_point.or(by_leg);
            return path.filter(|path| over_fix(path).is_none_or(|ft| ft >= -OFF_FIX_FT));
        }
        by_leg.filter(|path| over_fix(path).is_some_and(|ft| ft.abs() <= OFF_FIX_FT))
    }

    /// So far before the threshold this place lies along the course of the last leg, feet.
    fn before_ft(&self, at: LatLon) -> f64 {
        -at.about(self.threshold, self.course_deg).along_nm * FEET_PER_NM
    }

    /// How high above the sea the path is so far before the threshold.
    fn height_ft(&self, before_ft: f64) -> f64 {
        self.over_ft + before_ft * self.slope()
    }

    /// How high above the sea an aircraft is by its altimeter, which reckons with the standard atmosphere, in air of
    /// this temperature. It counts from the ground at the threshold, where the setting of the altimeter comes from.
    fn by_air(&self, altitude: Feet, outside: Celsius) -> Option<f64> {
        let ground_ft = self.over_ft - self.crossing_ft;
        let height_ft = true_altitude_ft(altitude.0, outside.0, ground_ft);
        height_ft.is_finite().then_some(height_ft)
    }

    /// How it lies to an aircraft so far before the threshold and at this height above the sea, on an approach of this
    /// level. None behind the place where the path comes to the ground.
    fn lies(&self, before_ft: f64, height_ft: f64, level: Approach) -> Option<Lies> {
        let to_go = before_ft + self.crossing_ft / self.slope();
        let least = if level == Approach::Lpv {
            LEAST_FINE_FT
        } else {
            LEAST_FT
        };
        let opened = to_go * libm::tan((self.angle_deg * PART).to_radians());
        let full_ft = opened.clamp(least, MOST_FT);
        let above_ft = self.height_ft(before_ft) - height_ft;
        (to_go > 0.0).then_some(Lies {
            above: above_ft / full_ft,
            above_ft,
            limits: (level == Approach::LnavVnav).then_some(ALLOWED_FT / full_ft),
            is_by_air: false,
            slope: self.slope(),
        })
    }
}

/// Where the aircraft is and how high above the sea, by satellites whose word counts for a height.
fn place(position: &Position, augmentation: &Augmentation) -> Option<(LatLon, f64)> {
    let is_corrected = augmentation.corrects(position);
    let height = position.height_above_sea.valid();
    let place = position.place().zip(height);
    let place = place.filter(|_| is_sure(position) && is_corrected);
    place.map(|(at, height)| (at, height.0))
}

/// So far before the end of the active leg the aircraft is along it, nautical miles. It is below zero behind that.
fn to_go_nm(active: &ActiveLeg, at: LatLon) -> Option<f64> {
    let end = active.leg().known_end()?;
    if let Path::Arc { centre, turn, .. } = *active.leg().leg().path() {
        let round_deg = turn.sign() * (centre.course_deg(end) - centre.course_deg(at));
        // It is behind the end for the first 60 degrees, and all the rest of the circle before it.
        let round_deg = wrap_180(round_deg - 120.0) + 120.0;
        return Some(centre.distance_nm(end) * round_deg.to_radians());
    }
    let from = active.from().filter(|from| from.distance_nm(end) > SAME_NM);
    let back_deg = from.map(|from| end.course_deg(from));
    Some(back_deg.map_or_else(|| at.distance_nm(end), |deg| at.about(end, deg).along_nm))
}

impl FlightPlan {
    /// So far before the threshold of the `path` the aircraft is along the legs that are left to the one at `end`, feet.
    /// The last of them leads straight to it.
    fn before_ft(&self, path: &PathDown, at: LatLon, end: usize) -> Option<f64> {
        let plan = self.navigation.plan();
        let active = self.navigation.active_place()?;
        if active == end {
            return Some(path.before_ft(at));
        }
        let later = plan.distance(active.saturating_add(1)..end.saturating_add(1));
        let there = plan.legs().get(end)?.known_end()?;
        let to_go = to_go_nm(self.navigation.active()?, at)?;
        Some(path.before_ft(there) + (to_go + later.nm) * FEET_PER_NM)
    }

    /// The path down of the approach that is flown, while satellites are the source of the course. It guides from when
    /// the final fix, or without one the missed approach point, is the active waypoint until the missed approach is
    /// flown, and it is shown before that on the leg before it: PFD-063, PFD-302.
    ///
    /// `altitude` is what the altimeter says of the height above the sea.
    pub(crate) fn glidepath(
        &self,
        now: Time,
        readings: &Readings<'_>,
        altitude: Option<Feet>,
        augmentation: &Augmentation,
    ) -> Option<Glidepath> {
        // The scale of one that has lost its path says so.
        if !self.published()?.has_glidepath() {
            return None;
        }
        let (level, course) = self.final_course()?;
        let plan = self.navigation.plan();
        let find = |role| plan.legs().iter().position(|leg| leg.role() == role);
        let end = find(FixRole::MissedApproachPoint)?;
        let fix = find(FixRole::Final);
        let first = fix.unwrap_or(end);
        let active = self.navigation.active_place()?;
        let is_before = active.saturating_add(1) == first;
        let is_there = is_before || (first..=end).contains(&active);
        if !is_there || plan.legs().get(active)?.part() != Part::Approach {
            return None;
        }
        let loaded = plan.procedure(ProcedureKind::Approach)?;
        let kept = self.approach.path_of(loaded);
        let behind_fix = plan.distance(first.saturating_add(1)..end.saturating_add(1));
        let legs = [fix, Some(end)].map(|place| plan.legs().get(place?));
        let path = kept.and_then(|kept| PathDown::of(level, kept, &course, legs, behind_fix));
        let path = path.filter(|_| behind_fix.is_whole);
        let position = told(readings.position, UnitKind::SatelliteReceiver, 1, now);
        let guide = self.approach.service.guide;
        let placed = path.and_then(|path| match guide {
            Guide::Satellites => place(&position, augmentation),
            Guide::Nothing => None,
            Guide::Air => {
                let air = told(readings.air, UnitKind::AirData, 1, now);
                let height = path.by_air(altitude?, air.outside_temperature.valid()?);
                position.place().filter(|_| is_sure(&position)).zip(height)
            }
        });
        let Some((path, (at, height_ft))) = path.zip(placed) else {
            return (!is_before).then_some(Glidepath::Missing);
        };
        let lies = Lies {
            is_by_air: guide == Guide::Air,
            ..path.lies(self.before_ft(&path, at, end)?, height_ft, level)?
        };
        Some(if is_before {
            Glidepath::Preview(Lies {
                limits: None,
                ..lies
            })
        } else {
            Glidepath::Guides(Lies {
                limits: lies.limits.filter(|_| active > first),
                ..lies
            })
        })
    }
}
