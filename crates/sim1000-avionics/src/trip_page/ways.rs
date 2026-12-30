// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The way for which the figures are: some legs of a flight plan, or the straight one between two waypoints.

use avionics_base::earth::LatLon;
use avionics_plan::{Distance, Here, Plan, PlanLeg};

use super::figures::Way;
use super::{End, Legs};
use crate::flight_plan::{FlightPlan, Variation};
use crate::plan_list;
use crate::stored_plans::{PLANS, StoredPlans};

/// A way with the names and coordinates of its ends.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Named {
    pub(super) ends: [End; 2],
    pub(super) ends_at: [Option<LatLon>; 2],
    pub(super) way: Way,
}

/// The end of a leg.
fn end(leg: Option<&PlanLeg>) -> End {
    let point = leg.and_then(PlanLeg::ends_at);
    point.map_or(End::Unknown, |point| End::Waypoint(point.ident))
}

/// The nautical miles of a distance without a gap.
fn whole(distance: Distance) -> Option<f64> {
    distance.is_whole.then_some(distance.nm)
}

/// The way of a `plan` that nobody flies.
pub(super) fn of_stored<const LEGS: usize>(
    plan: &Plan<LEGS>,
    legs: Legs,
    variation: Variation,
) -> Named {
    let (first, last) = match legs {
        // The missed approach is not flown on a trip.
        Legs::All => (0, plan.to_landing().end.saturating_sub(1)),
        Legs::Leg(number) => (number.saturating_sub(1), number),
    };
    let along = |from: usize, to: usize| {
        let behind = from.saturating_add(1)..to.saturating_add(1);
        whole(plan.distance(behind))
    };
    let [begins, ends] = [first, last].map(|place| plan.legs().get(place));
    if begins.is_none() || ends.is_none() || first == last {
        return Named {
            ends: [end(begins), End::Unknown],
            ends_at: [begins.and_then(PlanLeg::known_end), None],
            way: Way::default(),
        };
    }
    let is_single = first.saturating_add(1) == last;
    let course = || {
        let true_deg = plan.figures().nth(last)?.course_deg?;
        plan_list::from_north(true_deg, (variation.0)(begins?.known_end()?)?)
    };
    Named {
        ends: [end(begins), end(ends)],
        ends_at: [
            begins.and_then(PlanLeg::known_end),
            ends.and_then(PlanLeg::known_end),
        ],
        way: Way {
            nm: along(first, last),
            before_nm: along(0, first),
            track: is_single.then(course).flatten(),
            to: ends.and_then(PlanLeg::known_end),
        },
    }
}

/// The way of the plan that is flown, from where the aircraft is.
pub(super) fn of_active(
    plan: &FlightPlan,
    legs: Legs,
    here: Option<LatLon>,
    variation: Variation,
) -> Named {
    let navigation = plan.navigation();
    let all = navigation.plan().legs();
    let active = navigation.active();
    let here = Here { at: here };
    let named = |to: End, way: Way| Named {
        ends: [End::Here, to],
        ends_at: [here.at, way.to],
        way,
    };
    let (place, nm) = match legs {
        Legs::All => {
            let left = navigation.remaining(here).and_then(whole);
            let Some(now) = navigation.active_place() else {
                // It flies to a point outside of the plan, or nowhere yet.
                let to = active.map(|active| active.leg());
                let way = Way {
                    nm: left,
                    before_nm: Some(0.0),
                    track: None,
                    to: to.and_then(PlanLeg::known_end),
                };
                return named(end(to), way);
            };
            let landing = navigation.plan().to_landing().end;
            let behind = if landing > now { landing } else { all.len() };
            (behind.saturating_sub(1), left)
        }
        Legs::Leg(number) => {
            // There is no way to the end of one that is flown.
            let way = navigation.distance_to(number, here);
            (number, way.and_then(whole))
        }
    };
    let is_single = matches!(legs, Legs::Leg(_)) || navigation.active_place() == Some(place);
    let course = || plan_list::course(navigation, place, here, variation);
    let leg = all.get(place);
    named(
        end(leg),
        Way {
            nm,
            before_nm: Some(0.0),
            track: is_single.then(course).flatten(),
            to: leg.and_then(PlanLeg::known_end),
        },
    )
}

/// The way between two places.
pub(super) fn between([from, to]: [Option<LatLon>; 2], variation: Variation) -> Way {
    let both = from.zip(to);
    let course = || {
        // From a place to itself there is none.
        let (from, to) = both.filter(|(from, to)| from != to)?;
        plan_list::from_north(from.course_deg(to), (variation.0)(from)?)
    };
    Way {
        nm: both.map(|(from, to)| from.distance_nm(to)),
        before_nm: Some(0.0),
        track: course(),
        to,
    }
}

/// The number of the plan so many `clicks` further on among those that are there, the active one with 0 before them.
pub(super) fn plan_after(number: usize, clicks: i8, stored: Option<&StoredPlans>) -> usize {
    let is_there = |number: &usize| {
        let place = number.checked_sub(1);
        place.is_none_or(|place| stored.is_some_and(|stored| stored.name(place).is_some()))
    };
    let mut number = number;
    for _ in 0..clicks.unsigned_abs() {
        let next = if clicks > 0 {
            (number.saturating_add(1)..=PLANS).find(is_there)
        } else {
            (0..number).rev().find(is_there)
        };
        let Some(next) = next else {
            break;
        };
        number = next;
    }
    number
}

#[cfg(test)]
mod tests;
