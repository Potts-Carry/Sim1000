// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the maps show of the way down: where it begins and ends, and the altitudes on the way.

use avionics_base::navdata::AltitudeLimit;
use avionics_plan::{ActiveLeg, AtEnd, CrewAltitude, LegId, PlanLeg, Profile, Progress};

use super::altitudes::is_blank;
use super::{VerticalNavigation, designated};
use crate::altitude_entry::CrossingAltitude;
use crate::engine_strip::Counted;
use crate::flight_plan::{LEGS, Navigation};

/// Where an altitude comes from at which a point is to be crossed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConstraintKind {
    /// The crew has given it.
    Own,
    /// It is published, and the way down leads to it.
    Designated,
    /// It is published, and no way leads down to it.
    Published,
}

/// The altitude at which a point is to be crossed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Constraint {
    /// It. Of two altitudes it is the lower one.
    pub altitude: CrossingAltitude,
    /// The point is not to be crossed higher, and not lower.
    pub bounds: [bool; 2],
    /// Where it comes from.
    pub kind: ConstraintKind,
    /// It cannot be flown: the one before it is lower, or too close.
    pub is_barred: bool,
}

/// How far before the end of its leg the way down begins and ends.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Ends {
    /// The leg.
    pub(crate) leg: LegId,
    /// Its end, nautical miles: nought but on a direct course to a place before the waypoint.
    pub(crate) bottom_nm: f64,
    /// Its beginning. None: that is behind.
    pub(crate) top_nm: Option<f64>,
}

/// The way down along the plan, for whoever draws that.
pub(crate) struct WayDown<'a> {
    navigation: &'a Navigation,
    profile: Option<Profile<LEGS>>,
    /// Where it lies. None: nobody is led down.
    pub(crate) ends: Option<Ends>,
}

impl WayDown<'_> {
    /// The altitude at which the end of the leg at this place in the plan is to be crossed, as long as that is ahead.
    pub(crate) fn constraint(&self, place: usize) -> Option<Constraint> {
        if self.navigation.progress(place) == Some(Progress::Behind) {
            return None;
        }
        let constraint = self.of(self.navigation.plan().legs().get(place)?)?;
        Some(Constraint {
            is_barred: self.is_barred(place),
            ..constraint
        })
    }

    /// That at the end of the active leg. A direct course can lead beside the plan, where nothing bars it.
    pub(crate) fn constraint_ahead(&self) -> Option<Constraint> {
        let constraint = self.of(self.navigation.active()?.leg())?;
        let place = self.navigation.active_place();
        Some(Constraint {
            is_barred: place.is_some_and(|place| self.is_barred(place)),
            ..constraint
        })
    }

    /// Whether the altitude at this place in the plan cannot be flown.
    fn is_barred(&self, place: usize) -> bool {
        let end = self.profile.as_ref().and_then(|its| its.ends().nth(place));
        matches!(end, Some(AtEnd::Unfit { .. }))
    }

    fn of(&self, leg: &PlanLeg) -> Option<Constraint> {
        if is_blank(leg) {
            return None;
        }
        let published = leg.leg().altitude;
        let its = CrossingAltitude::of(CrewAltitude::Published, published);
        let counts = designated(self.navigation.plan(), leg);
        let kind = match counts {
            Some(_) if counts == its => ConstraintKind::Designated,
            Some(_) => ConstraintKind::Own,
            None => ConstraintKind::Published,
        };
        let limit = match leg.crew_altitude() {
            CrewAltitude::Own(own) if counts.is_some() => Some(own),
            CrewAltitude::Level(_) if counts.is_some() => None,
            _ => published,
        };
        Some(Constraint {
            altitude: counts.or(its)?,
            bounds: match limit {
                None | Some(AltitudeLimit::At(_)) => [true, true],
                Some(AltitudeLimit::AtOrBelow(_)) => [true, false],
                Some(AltitudeLimit::AtOrAbove(_) | AltitudeLimit::Between(..)) => [false, true],
            },
            kind,
            is_barred: false,
        })
    }
}

impl VerticalNavigation {
    /// Where the way down lies, while there is one to follow.
    pub(crate) fn ends(&self, navigation: &Navigation) -> Option<Ends> {
        let way = self.found.ok()?;
        let (numbers, _) = self.path?;
        let descent = way.descent?;
        if !self.leads_down(&numbers, &way, &descent) {
            return None;
        }
        let flown = navigation.active().filter(|its| its.leg().id() == way.leg);
        let direct = flown.and_then(ActiveLeg::direct);
        let left = self.aircraft.at.and_then(|at| navigation.guidance(at));
        // Behind the place where it is to be reached the altitude still counts at the waypoint itself.
        let is_before = |nm: &f64| left.is_some_and(|left| left.to_go_nm > *nm);
        let bottom_nm = direct.map(|direct| direct.before_nm).filter(is_before);
        let bottom_nm = bottom_nm.unwrap_or(0.0);
        let is_ahead = !descent.has_begun && descent.top_nm > 0.0;
        Some(Ends {
            leg: way.leg,
            bottom_nm,
            top_nm: is_ahead.then_some(bottom_nm + descent.to_go_nm - descent.top_nm),
        })
    }
}

impl Counted {
    /// The way down along the active plan.
    pub(crate) fn way_down(&self) -> WayDown<'_> {
        let navigation = self.plan.navigation();
        WayDown {
            navigation,
            profile: self.vertical.profile(navigation),
            ends: self.vertical.ends(navigation),
        }
    }
}
