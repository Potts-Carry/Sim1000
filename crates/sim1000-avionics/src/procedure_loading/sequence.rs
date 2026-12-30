// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The legs of the procedure that is chosen, from the database or, for a visual approach, from its runway.

use core::fmt::{self, Write};

use avionics_base::earth::LatLon;
use avionics_base::legs::{Code, Fix, Given, Leg};
use avionics_base::memory::{Ident, List};
use avionics_base::navdata::{
    FixRole, MOST_PROCEDURE_LEGS, NavPoint, PointKind, ProcedureKind, ProcedureLeg,
};
use avionics_plan::{
    EndRunway, LoadedProcedure, Numbers, Plan, PlanEnd, PlanLeg, PlanRules, ProcedureAirport,
};

use super::choices::{Choices, threshold};
use super::{STEPS, Titled, Trouble, steps};
use crate::flight_plan::{LEGS, RULES, STORED_NUMBERS, Variation};
use crate::leg_name::LegName;
use crate::plan_list::from_north;

/// The way from the first waypoint of a visual approach to the final fix and from there to the threshold, nautical
/// miles. Basis: derived from 02177-03b#fig-5-73.
const STRAIGHT_NM: f64 = 2.5;
const FINAL_NM: f64 = 1.0;

pub(super) type Legs = List<ProcedureLeg, MOST_PROCEDURE_LEGS>;

/// A leg of the sequence.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SequenceLine {
    /// What it is called.
    pub name: LegName,
    /// Its course or heading, from the north of the display, in whole degrees from 1 to 360.
    pub course: Option<u16>,
    /// Its length in nautical miles.
    pub distance_nm: Option<f64>,
}

/// The legs of the procedure that is chosen, as many as are in sight.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Sequence {
    /// Those that are.
    pub lines: [Option<SequenceLine>; STEPS],
    /// What the first of all is, in sight or not.
    pub begins: Option<FixRole>,
    /// How many there are above them.
    pub above: usize,
    /// How many there are.
    pub all: usize,
    /// The one on which the cursor stands while it is in their box, counted from the first of all.
    pub selected: usize,
    /// By which one knows whether all of them are still the same.
    pub(super) mark: Mark,
}

/// What is left of a text, by which one knows whether another one is the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Mark(u64);

impl Default for Mark {
    fn default() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }
}

impl Write for Mark {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        for byte in text.bytes() {
            self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
        }
        Ok(())
    }
}

impl Mark {
    fn of(legs: &Legs) -> Self {
        let mut mark = Self::default();
        // It takes every letter, so nothing can fail here.
        write!(mark, "{legs:?}").ok();
        mark
    }
}

impl Sequence {
    /// Whether the other one is of the same legs, whichever of them are in sight.
    pub(super) fn is_of(&self, other: &Self) -> bool {
        (self.all, self.mark) == (other.all, other.mark)
    }

    /// Whether it shows them alike too, wherever the cursor stands.
    pub(super) fn is_as(&self, other: &Self) -> bool {
        self.is_of(other) && self.lines == other.lines
    }

    /// Where the cursor comes to with so many clicks, and how many legs are above those in sight then. No more of them
    /// move than that needs.
    pub(super) fn turned(&self, clicks: i8, kind: ProcedureKind) -> (usize, usize) {
        let to = self.selected.saturating_add_signed(clicks.into());
        let to = to.min(self.all.saturating_sub(1));
        let lowest = to.saturating_add(1).saturating_sub(steps(kind));
        (to, self.above.clamp(lowest, to))
    }
}

impl Choices<'_> {
    /// All legs of `procedure`. One of which not all can be told is not told at all.
    pub(super) fn legs(
        &self,
        (procedure, is_in_database): &(LoadedProcedure, bool),
    ) -> Result<Legs, Trouble> {
        let transition = procedure.transition.as_ref().map(|name| name.as_str());
        if !is_in_database {
            let titled = Titled {
                title: procedure.title,
                guidance: procedure.guidance,
                nth: 0,
            };
            let end = self.visual_end(&titled)?.ok_or(Trouble::Changed)?;
            return visual(&end, transition.is_some());
        }
        let mut legs = Legs::new();
        let mut has_room = true;
        let is_there =
            self.database
                .procedure(&self.airport, &procedure.key, transition, &mut |leg| {
                    has_room &= legs.push(leg.clone()).is_ok();
                });
        match is_there {
            Ok(true) if !has_room => Err(Trouble::TooMany),
            Ok(true) if legs.is_empty() => Err(Trouble::Unreadable),
            Ok(true) => Ok(legs),
            Ok(false) => Err(Trouble::Changed),
            Err(_) => Err(Trouble::Unreadable),
        }
    }
}

/// The way down to a runway in sight: straight in, or from vectors along the course of the runway. Behind the
/// threshold it goes on that way until the crew does something else, which is derived from 02177-03b#fig-5-73.
fn visual(end: &EndRunway, is_straight: bool) -> Result<Legs, Trouble> {
    let before = |nm: f64| end.threshold.moved(end.course_deg + 180.0, nm);
    let point = |ident: &str, at: LatLon| {
        let ident = Ident::new(ident).map_err(|_| Trouble::TooMany);
        ident.map(|ident| NavPoint::new(ident, PointKind::Fix, at))
    };
    let fix = |point: &NavPoint| Fix {
        ident: point.ident,
        at: point.at,
    };
    let runway = NavPoint::new(threshold(&end.ident)?, PointKind::Fix, end.threshold);
    let last = point("FINAL", before(FINAL_NM))?;
    let mut legs = Legs::new();
    let mut put = |leg| legs.push(leg).map_err(|_| Trouble::TooMany);
    if is_straight {
        let first = point("STRGHT", before(FINAL_NM + STRAIGHT_NM))?;
        // It is no initial fix of a published approach: 02177-03b#fig-5-73 writes nothing behind it.
        put(ProcedureLeg::to(first, FixRole::Enroute))?;
        put(ProcedureLeg::to(last, FixRole::Final))?;
    } else {
        let mut leg = Leg::course(fix(&last), end.course_deg);
        leg.role = FixRole::Final;
        put(ProcedureLeg {
            leg,
            point: Some(last),
        })?;
    }
    let from = fix(&runway);
    put(ProcedureLeg::to(runway, FixRole::MissedApproachPoint))?;
    let mut on = until_the_crew(from, end.course_deg)?;
    on.role = FixRole::Missed;
    put(ProcedureLeg {
        leg: on,
        point: None,
    })?;
    Ok(legs)
}

/// From `fix` on along a course until the crew ends it.
fn until_the_crew(fix: Fix, course_deg: f64) -> Result<Leg, Trouble> {
    let given = Given {
        fix: Some(fix),
        course_deg: Some(course_deg),
        ..Given::default()
    };
    Leg::coded(Code::Fm, &given).map_err(|_| Trouble::Unreadable)
}

/// A plan with nothing but this `procedure`. The legs of a departure begin with the runway or the airport at the `end`
/// of the plan, and those of an arrival lead there: 02177-03b#fig-5-68 and #fig-5-70. The rules of the plan are asked
/// whether it could take them.
pub(super) fn alone(
    procedure: &LoadedProcedure,
    end: &PlanEnd,
    legs: &Legs,
) -> Result<Plan<LEGS>, Trouble> {
    const ALONE: PlanRules = PlanRules {
        procedure_airport: ProcedureAirport::ItsOwn,
        ..RULES
    };
    let mut plan = Plan::<LEGS>::new(ALONE);
    let mut numbers: Numbers = STORED_NUMBERS;
    if procedure.kind == ProcedureKind::Approach {
        plan.load(*procedure, legs, &mut numbers)
    } else {
        plan.load_at(end.clone(), *procedure, legs, &mut numbers)
    }
    .map_err(Trouble::from)?;
    Ok(plan)
}

/// The `legs` of such a `plan` for a procedure of this `kind`, with their courses and distances, from the north of a
/// display. So many are `above` those in sight, or fewer where the last ones would not fill the box.
pub(super) fn sequence(
    plan: &Plan<LEGS>,
    (kind, legs): (ProcedureKind, &Legs),
    variation: Variation,
    above: usize,
) -> Sequence {
    let all = plan.legs().len();
    let above = above.min(all.saturating_sub(steps(kind)));
    let mut sequence = Sequence {
        lines: [None; STEPS],
        begins: plan.legs().first().map(PlanLeg::role),
        above,
        all,
        selected: above,
        mark: Mark::of(legs),
    };
    let mut from: Option<LatLon> = None;
    let rows = plan.legs().iter().zip(plan.figures());
    let last = above.saturating_add(STEPS);
    for (place, (leg, figures)) in rows.take(last).enumerate() {
        let end = leg.known_end();
        // A course begins where the leg does, and one of its own is told also where nobody knows that place: there
        // the end is as good to know how far off north is.
        let at = from.or(end);
        let east = at.and_then(|at| (variation.0)(at));
        let course = figures.course_deg.zip(east);
        let line = place.checked_sub(above);
        if let Some(line) = line.and_then(|line| sequence.lines.get_mut(line)) {
            *line = Some(SequenceLine {
                name: LegName::of(leg),
                course: course.and_then(|(deg, east)| from_north(deg, east)),
                distance_nm: figures.nm,
            });
        }
        // From an altitude the aircraft goes on from somewhere near.
        from = end.or(from);
    }
    sequence
}
