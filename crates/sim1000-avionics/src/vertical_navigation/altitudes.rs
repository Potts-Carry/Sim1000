// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What stands beside each point of the active flight plan for its altitude.

use avionics_base::legs::{End, Path};
use avionics_base::navdata::{AltitudeLimit, FixRole};
use avionics_base::readings::Readings;
use avionics_base::time::Time;
use avionics_plan::{AtEnd, CrewAltitude, Part, Plan, PlanLeg, Profile, Progress};

use super::{designated, is_behind_final};
use crate::altitude_entry::CrossingAltitude;
use crate::engine_strip::Counted;
use crate::flight_plan::{LEGS, Navigation};
use crate::multi_function_display::PLAN_LINES;
use crate::plan_list::{Line, PlanList, places};

/// The altitude of a point in the list.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum PointAltitude {
    /// Nothing at all stands there.
    #[default]
    Blank,
    /// It has none.
    Room {
        /// The crew can enter one.
        is_open: bool,
    },
    /// The way down leads to this one.
    Counts {
        /// So high.
        altitude: CrossingAltitude,
        /// The crew has given it, and the database has none or another one.
        is_own: bool,
        /// It cannot be flown: the one before it is lower, or too close.
        is_barred: bool,
    },
    /// The database has this one, and no way leads down to it.
    Published(AltitudeLimit),
    /// About so high the aircraft will be there, in feet above the sea.
    Expected(f64),
}

impl PointAltitude {
    /// What stands beside the end of a leg in a plan that is only stored. It keeps no altitude, and there is not even
    /// room for one where the leg ends at an altitude itself: 02177-03b#fig-5-66.
    pub(crate) const fn stored(leg: &PlanLeg) -> Self {
        match leg.leg().end() {
            End::Altitude(_) => Self::Blank,
            _ => Self::Room { is_open: true },
        }
    }
}

/// What tells the altitudes of a plan.
pub(super) struct Altitudes<'a> {
    navigation: &'a Navigation,
    profile: Option<Profile<LEGS>>,
    /// Higher the aircraft does not come: feet above the sea.
    level_ft: Option<f64>,
}

/// Whether the crew can give the end of this leg an altitude that the way down can lead to. It has to be a point that
/// is ahead, and what comes behind the final fix belongs to the path of the approach.
pub(crate) fn is_open(navigation: &Navigation, place: usize) -> bool {
    let plan = navigation.plan();
    let is_ahead = !matches!(navigation.progress(place), Some(Progress::Behind));
    let leg = plan.legs().get(place).filter(|_| is_ahead && place > 0);
    leg.is_some_and(|leg| leg.ends_at().is_some() && leads_down(plan, leg) && !is_hold(leg))
}

/// Whether a way down can lead to the end of this leg: not behind the final fix, nor in a missed approach.
pub(crate) fn leads_down(plan: &Plan<LEGS>, leg: &PlanLeg) -> bool {
    !leg.role().is_missed() && !is_behind_final(plan, leg)
}

const fn is_hold(leg: &PlanLeg) -> bool {
    matches!(leg.leg().path(), Path::Hold { .. })
}

/// Whether no altitude stands beside this one, not even that there is none: where the crew ends the leg, at the end
/// of an approach and on a hold, as in 02177-03b#fig-5-55 and #fig-5-57.
pub(super) fn is_blank(leg: &PlanLeg) -> bool {
    matches!(leg.leg().end(), End::Crew)
        || leg.role() == FixRole::MissedApproachPoint
        || is_hold(leg)
}

/// Whether the aircraft climbs on this leg, so that nothing can be told from the way down.
fn climbs(plan: &Plan<LEGS>, leg: &PlanLeg) -> bool {
    matches!(
        leg.part(),
        Part::Origin | Part::BeforeDeparture | Part::Departure
    ) || leg.role().is_missed()
        || is_behind_final(plan, leg)
}

impl Altitudes<'_> {
    /// What stands beside the leg at `place`.
    pub(super) fn at(&self, place: usize) -> PointAltitude {
        let plan = self.navigation.plan();
        let Some(leg) = plan.legs().get(place).filter(|leg| !is_blank(leg)) else {
            return PointAltitude::Blank;
        };
        match self.navigation.progress(place) {
            // No leg leads to where the plan begins.
            Some(Progress::Behind) if place == 0 => return PointAltitude::Blank,
            Some(Progress::Behind) => return PointAltitude::Room { is_open: false },
            _ => {}
        }
        let end = self
            .profile
            .as_ref()
            .and_then(|profile| profile.ends().nth(place));
        if let Some(altitude) = designated(plan, leg) {
            let published = CrossingAltitude::of(CrewAltitude::Published, leg.leg().altitude);
            return PointAltitude::Counts {
                altitude,
                is_own: published != Some(altitude),
                is_barred: matches!(end, Some(AtEnd::Unfit { .. })),
            };
        }
        if let Some(published) = leg.leg().altitude {
            return PointAltitude::Published(published);
        }
        match (end, self.level_ft) {
            (Some(AtEnd::Between(ft)), Some(level_ft)) if !climbs(plan, leg) => {
                PointAltitude::Expected(ft.min(level_ft))
            }
            _ => PointAltitude::Room {
                is_open: is_open(self.navigation, place),
            },
        }
    }
}

impl Counted {
    /// Gives the points of the `list` of the active plan their altitudes. Before the way down the aircraft is taken to
    /// stay where it is, or to come to the altitude that is selected if that is higher: requirement VNV-099.
    pub(crate) fn tell_altitudes(
        &self,
        list: &mut PlanList<PLAN_LINES>,
        now: Time,
        readings: &Readings<'_>,
    ) {
        let navigation = self.plan.navigation();
        let selected = self.instruments.selected.shown(now).feet;
        let level_ft = self
            .altitude_above_sea(now, readings)
            .map(|altitude| selected.map_or(altitude.0, |feet| altitude.0.max(feet.into())));
        let altitudes = Altitudes {
            navigation,
            profile: self.vertical.profile(navigation),
            level_ft,
        };
        for (line, place) in list.lines.iter_mut().zip(places(navigation, list.above)) {
            if let Some((Line::Point(point), place)) = line.as_mut().zip(place) {
                point.altitude = altitudes.at(place);
            }
        }
    }
}
