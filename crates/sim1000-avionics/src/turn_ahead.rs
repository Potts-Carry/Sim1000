// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The turn from the active leg to the next one, before it begins: 02177-03b#when-does-turn-anticipation-begin.

use avionics_base::earth::{LatLon, wrap_180, wrap_360};
use avionics_base::legs::{Path, Row, Segment, Side};
use avionics_base::navdata::FixRole;
use avionics_base::readings::Bearing;
use avionics_base::time::Time;
use avionics_systems::selected::SelectedHeading;

use crate::engine_strip::{Counted, is_dark};
use crate::flight_plan::FlightPlan;
use crate::flight_plan::reckoned::Whereabouts;

/// So many seconds before it begins the box at the top says so.
const SAYS_S: u8 = 10;
/// So many seconds before it begins a steep one has its message: requirement ANN-266.
const STEEP_S: f64 = 15.0;
/// A steep turn leads farther round than this, degrees: requirement ANN-266.
const STEEP_DEG: f64 = 90.0;
/// A smaller change of the course is no turn to one side. Basis: assumed, requirement MAP-244.
const LEAST_DEG: f64 = 5.0;
const SECONDS: f64 = 3_600.0;
/// Two centres that are nearer to each other are one, nautical miles. The smallest turn is wider by far.
const ONE_CENTRE_NM: f64 = 0.01;

/// How the crew is told of what follows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Follows {
    /// A turn to this side.
    Turn(Side),
    /// Another course.
    Course,
    /// A heading.
    Heading,
}

/// What the box at the top of the flight display says of the next leg.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Announced {
    /// What follows.
    pub follows: Follows,
    /// The course or the heading of the next leg, from 1 to 360 degrees from the north of the display.
    pub degrees: u16,
    /// The seconds until the turn begins. None: now.
    pub seconds: Option<u8>,
    /// The words flash, and this is the half in which they are not there.
    pub is_dark: bool,
}

/// The change from the active leg to the next one as it lies ahead.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Corner {
    /// How far it is to where it begins, nautical miles. Below nothing in the turn.
    nm: f64,
    /// The true course or heading behind it, degrees.
    onto_deg: f64,
    /// How far it leads round, degrees, above nothing to the right.
    by_deg: f64,
    is_heading: bool,
}

impl Corner {
    /// That at the end of the active leg with the aircraft `at` this place. None where the plan does not go on
    /// by itself, where no place ends the leg, and before a hold and a procedure turn, whose way in is another
    /// one.
    fn of(plan: &FlightPlan, at: LatLon) -> Option<Self> {
        let navigation = plan.navigation();
        let place = navigation
            .next_place()
            .filter(|_| navigation.waits().is_none())?;
        // It waits only once it is there, and is not going on before that either.
        let is_final = navigation.active()?.leg().role() == FixRole::MissedApproachPoint;
        if is_final && !navigation.goes_missed() {
            return None;
        }
        let next = navigation.plan().legs().get(place)?;
        let row = navigation.flown().map(|flown| flown.row())?;
        if matches!(next.leg().path(), Path::Hold { .. }) {
            return None;
        }
        let to_go_nm = navigation.guidance(at)?.to_go_nm;
        if let Some(rest) = &row.next.turning {
            // The first half of a turn that cuts the corner belongs to the active leg. One onto a line that is
            // met on the way begins where the leg ends.
            let first = row.segments.last().filter(|last| is_one_turn(last, rest));
            let [nm, by_deg] = first.map_or([0.0; 2], |half| [half.length_nm(), half.turned_deg()]);
            return Some(Self {
                nm: to_go_nm - nm,
                onto_deg: rest.end_course_deg(),
                by_deg: by_deg + rest.turned_deg(),
                is_heading: false,
            });
        }
        let onto_deg = navigation.plan().figures().nth(place)?.course_deg?;
        let near_deg = wrap_180(onto_deg - row.next.course_deg);
        let by_deg = match next.leg().turn {
            Some(side) if side.sign() * near_deg < 0.0 => near_deg + side.sign() * 360.0,
            _ => near_deg,
        };
        let corner = Self {
            nm: to_go_nm,
            onto_deg,
            by_deg,
            is_heading: matches!(next.leg().path(), Path::Heading { .. }),
        };
        // Beyond its end the leg waits until the aircraft has come back to it.
        (to_go_nm > 0.0).then_some(corner)
    }

    const fn follows(&self) -> Follows {
        match self.by_deg {
            _ if self.is_heading => Follows::Heading,
            by if by.abs() < LEAST_DEG => Follows::Course,
            by => Follows::Turn(Side::of(by)),
        }
    }
}

/// Whether the leg along this line ends in the middle of the turn onto the next one, which cuts the corner.
pub(crate) fn cuts_the_corner(row: &Row) -> bool {
    let halves = row.segments.last().zip(row.next.turning.as_ref());
    halves.is_some_and(|(first, rest)| is_one_turn(first, rest))
}

/// Whether both are parts of one turn: they go round one centre, which was worked out for each of them.
pub(crate) fn is_one_turn(one: &Segment, other: &Segment) -> bool {
    match (one, other) {
        (Segment::Arc { centre, .. }, Segment::Arc { centre: about, .. }) => {
            centre.distance_nm(*about) < ONE_CENTRE_NM
        }
        _ => false,
    }
}

/// Whether a steep turn is seconds ahead of the aircraft on this `ground`.
pub(crate) fn is_steep(plan: &FlightPlan, ground: &Whereabouts) -> bool {
    let corner = ground.at.and_then(|at| Corner::of(plan, at));
    let corner = corner.filter(|corner| corner.by_deg.abs() > STEEP_DEG);
    // A line can turn before its end too, as that of a procedure turn does.
    let along = plan.turn_along().filter(|turn| turn.change_deg > STEEP_DEG);
    let ways = [
        corner.map(|corner| corner.nm),
        along.map(|turn| turn.to_go_nm),
    ];
    let mut ways = ways.into_iter().flatten();
    ways.any(|nm| seconds(nm, ground).is_some_and(|seconds| seconds <= STEEP_S))
}

/// In how many seconds the aircraft comes `nm` farther at its speed over the `ground`. None while it stands.
fn seconds(nm: f64, ground: &Whereabouts) -> Option<f64> {
    let speed = ground.ground_speed.valid().filter(|speed| speed.0 > 0.0)?;
    Some(nm.max(0.0) * SECONDS / speed.0)
}

impl Counted {
    /// What there is to say of the turn ahead with the aircraft where `ground` has it.
    pub(crate) fn announced(&self, now: Time, ground: &Whereabouts) -> Option<Announced> {
        let corner = Corner::of(&self.plan, ground.at?)?;
        let east = ground.seen_from(self.setup.units.north).east.valid()?;
        let seconds = (seconds(corner.nm, ground)? + 0.5) as u8;
        let degrees = SelectedHeading::next_to(Bearing(wrap_360(corner.onto_deg - east.0)))?;
        (seconds <= SAYS_S).then(|| Announced {
            follows: corner.follows(),
            degrees: degrees.degrees(),
            seconds: Some(seconds).filter(|seconds| *seconds > 0),
            is_dark: is_dark(now),
        })
    }
}

#[cfg(test)]
mod tests;
