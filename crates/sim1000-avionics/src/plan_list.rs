// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The list of the active flight plan, of which a display shows so many lines at a time.
//!
//! Not here yet: airways, and the line for a point behind an approach. The cursor stands on no heading but
//! that of a procedure, and not where the plan begins and ends while it has no airport there: nothing here knows one
//! yet.

use avionics_base::earth::{LatLon, wrap_360};
use avionics_base::memory::Ident;
use avionics_base::navdata::ProcedureKind;
use avionics_base::readings::{Bearing, Readings};
use avionics_base::time::Time;
use avionics_plan::{Here, LoadedProcedure, Part, Plan, PlanLeg, Progress};
use avionics_systems::selected::SelectedHeading;

use crate::altitude_entry::AltitudeEntry;
use crate::dead_reckoning::Placed;
use crate::engine_strip::{Counted, is_dark};
use crate::flight_plan::{FlightPlan, LEGS, Navigation, Variation};
use crate::leg_name::LegName;
use crate::menu::Menu;
use crate::plan_comment::CommentEntry;
use crate::plan_work::{PlanWindow, PlanWork, Spot};
use crate::procedure_loading::threshold;
use crate::setup::North;
use crate::stored_plans::PlanName;
use crate::vertical_navigation::PointAltitude;

/// How the leg to a point is flown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stands {
    /// The plan begins here, so that no leg leads here.
    First,
    /// It is flown already.
    Behind,
    /// It is flown now.
    Active,
    /// It is still ahead, or nothing is flown.
    Ahead,
}

/// A point of the plan with the leg that leads to it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    /// What it is called, also where the leg ends at no point.
    pub name: LegName,
    /// How the leg stands.
    pub stands: Stands,
    /// Its course where it begins, from the north of the display, in whole degrees from 1 to 360. That it is
    /// the magnetic north there, and not the one where the aircraft is, is assumed.
    pub course: Option<u16>,
    /// Its length in nautical miles; of the active one what is left of it.
    pub distance_nm: Option<Placed<f64>>,
    /// Its altitude, where the list has a column for that.
    pub altitude: PointAltitude,
}

/// A line of the list.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Line {
    /// Where the plan begins or ends, above the point there.
    Heading {
        /// What that end is called.
        name: &'static str,
        /// The airport there.
        airport: Option<Ident>,
        /// Its runway as its threshold is called, where one is chosen.
        runway: Option<Ident>,
    },
    /// Above the points that belong to no procedure.
    Enroute,
    /// Above the points of a procedure of this kind.
    Procedure(ProcedureKind),
    /// Room for a point that can be entered.
    Room,
    /// A point.
    Point(Point),
}

/// Where the active leg is in the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActiveLines {
    /// The line of the point at which it begins, unless it begins somewhere else.
    pub from: Option<usize>,
    /// The line of the point to which it leads.
    pub to: usize,
}

/// The part of the list that a display with room for so many `LINES` shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlanList<const LINES: usize> {
    /// What the plan is called: the active one by where it begins and ends.
    pub name: PlanName,
    /// The lines from the top. Below a list that is shorter there is nothing.
    pub lines: [Option<Line>; LINES],
    /// The departure, the arrival and the approach that are in the plan.
    pub procedures: [Option<LoadedProcedure>; 3],
    /// How many lines are above the first of them.
    pub above: usize,
    /// How many lines the whole list has.
    pub all: usize,
    /// The active leg. Its lines are counted from the first of the list, and need not be among those shown.
    pub active: Option<ActiveLines>,
    /// The cursor, while it stands on the name.
    pub on_name: Option<NameCursor>,
    /// The cursor, while it stands in the list. Its line is among those shown.
    pub cursor: Option<ListCursor>,
    /// What the crew enters or is asked over the list.
    pub window: Option<PlanWindow>,
    /// The menu, on the flight display. It stands in the place of the list.
    pub menu: Option<Menu>,
}

/// The cursor on the name of the plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NameCursor {
    /// The comment that is being written. Without one the cursor stands on the whole name.
    pub entry: Option<CommentEntry>,
    /// It is in the dark half of its flashing.
    pub is_dark: bool,
}

/// The cursor of the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListCursor {
    /// Its line, counted from the first of the list. What is entered comes above it.
    pub line: usize,
    /// On what of the line it stands.
    pub on: CursorOn,
    /// It is in the dark half of its flashing.
    pub is_dark: bool,
}

/// On what of a line the cursor stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorOn {
    /// What it is called.
    Name,
    /// The altitude, or what is being entered in the place of that.
    Altitude(Option<AltitudeEntry>),
}

/// The kinds of procedures in the order in which they are flown.
const KINDS: [ProcedureKind; 3] = [
    ProcedureKind::Departure,
    ProcedureKind::Arrival,
    ProcedureKind::Approach,
];

impl<const LINES: usize> PlanList<LINES> {
    /// The procedure of this `kind`.
    #[must_use]
    pub fn procedure(&self, kind: ProcedureKind) -> Option<&LoadedProcedure> {
        let mut all = self.procedures.iter().flatten();
        all.find(|procedure| procedure.kind == kind)
    }
}

/// What a line is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Heading(Part),
    Room(Part),
    /// The leg at this place of the plan.
    Leg(usize),
}

/// The kind of the procedure that this part is, where it is one.
const fn procedure_of(part: Part) -> Option<ProcedureKind> {
    match part {
        Part::Departure => Some(ProcedureKind::Departure),
        Part::Arrival => Some(ProcedureKind::Arrival),
        Part::Approach => Some(ProcedureKind::Approach),
        Part::Origin | Part::BeforeDeparture | Part::Enroute | Part::Destination => None,
    }
}

/// Which lines there are, from the top. Where it begins, the enroute part and where it ends are always there. One
/// without points has a line in which to enter one, and the middle one always has it. A departure stands in the place
/// of where the plan begins, and an arrival and an approach before where it ends, to which no leg leads then:
/// 02177-03b#fig-5-69, #fig-5-71 and #fig-5-75.
fn kinds(navigation: &Navigation) -> impl Iterator<Item = Kind> {
    let plan = navigation.plan();
    let has = |kind| plan.procedure(kind).is_some();
    let departs = has(ProcedureKind::Departure);
    let (arrives, approaches) = (has(ProcedureKind::Arrival), has(ProcedureKind::Approach));
    let ends_alone = !arrives && !approaches;
    let heading = |part, is_there: bool| is_there.then_some(Kind::Heading(part)).into_iter();
    let legs = |part| plan.places(part).map(Kind::Leg);
    let room = |part, has_room: bool| has_room.then_some(Kind::Room(part)).into_iter();
    let is_empty = |part| plan.places(part).is_empty();
    let departure = heading(Part::Departure, departs)
        .chain(heading(Part::Origin, !departs))
        .chain(legs(Part::Origin))
        .chain(room(Part::Origin, !departs && is_empty(Part::Origin)))
        .chain(legs(Part::BeforeDeparture))
        .chain(legs(Part::Departure));
    let enroute = heading(Part::Enroute, true)
        .chain(legs(Part::Enroute))
        .chain(room(Part::Enroute, true));
    let arrival = heading(Part::Arrival, arrives)
        .chain(legs(Part::Arrival))
        .chain(heading(Part::Destination, ends_alone))
        .chain(legs(Part::Destination))
        .chain(room(
            Part::Destination,
            ends_alone && is_empty(Part::Destination),
        ));
    let approach = heading(Part::Approach, approaches)
        .chain(legs(Part::Approach))
        .chain(heading(Part::Destination, !ends_alone));
    departure.chain(enroute).chain(arrival).chain(approach)
}

/// The place in the plan of the leg on each line below so many others. None on a line without a leg.
pub(crate) fn places(navigation: &Navigation, above: usize) -> impl Iterator<Item = Option<usize>> {
    kinds(navigation).skip(above).map(|kind| match kind {
        Kind::Leg(place) => Some(place),
        Kind::Heading(_) | Kind::Room(_) => None,
    })
}

/// What the cursor can stand on at a line.
fn spot(navigation: &Navigation, kind: Kind) -> Option<Spot> {
    match kind {
        Kind::Leg(place) => {
            let leg = navigation.plan().legs().get(place);
            leg.map(|leg| Spot::Leg(leg.id()))
        }
        Kind::Room(part) => (part == Part::Enroute).then_some(Spot::Room),
        Kind::Heading(part) => procedure_of(part).map(Spot::Procedure),
    }
}

/// Every line on which the cursor can stand, from the top.
pub(crate) fn spots(navigation: &Navigation) -> impl Iterator<Item = Spot> {
    kinds(navigation).filter_map(|kind| spot(navigation, kind))
}

/// The line above the points of `part`. Of where the plan ends it has the runway of the approach there too, as in
/// 02177-03b#fig-5-75.
fn heading(navigation: &Navigation, part: Part) -> Line {
    if let Some(kind) = procedure_of(part) {
        return Line::Procedure(kind);
    }
    let plan = navigation.plan();
    let (name, end) = match part {
        Part::Origin => ("Origin", plan.origin()),
        Part::Destination => ("Destination", plan.destination()),
        _ => return Line::Enroute,
    };
    let approach = plan.procedure(ProcedureKind::Approach);
    let approach = approach.filter(|_| part == Part::Destination);
    let own = end.and_then(|end| end.runway.as_ref());
    let runway = approach
        .and_then(|approach| approach.runway)
        .or(own.map(|runway| runway.ident));
    Line::Heading {
        name,
        airport: end.map(|end| end.airport.ident),
        runway: runway.and_then(|runway| threshold(&runway).ok()),
    }
}

/// The names of the ends of a plan: their airports, and where it ends at none its last waypoint behind the origin, as
/// in 02177-03b#fig-5-69.
fn ends(plan: &Plan<LEGS>) -> [Option<Ident>; 2] {
    let own = [plan.origin(), plan.destination()];
    let [from, to] = own.map(|end| end.map(|end| end.airport.ident));
    let behind = plan.legs().iter().filter(|leg| leg.part() != Part::Origin);
    let last = behind.filter_map(PlanLeg::point).next_back();
    [from, to.or(last.map(|point| point.ident))]
}

/// A true course as one from magnetic north, which lies `east_deg` to the east of true north.
pub(crate) fn from_north(true_deg: f64, east_deg: f64) -> Option<u16> {
    let degrees = Bearing(wrap_360(true_deg - east_deg));
    SelectedHeading::next_to(degrees).map(SelectedHeading::degrees)
}

impl<const LINES: usize> PlanList<LINES> {
    /// The list of `plan` at `now`, by what the sensors say, with what the crew does there.
    pub(crate) fn now(
        (plan, counted): (&FlightPlan, &Counted),
        readings: &Readings<'_>,
        now: Time,
        work: &PlanWork,
    ) -> Self {
        let north = counted.setup.units.north;
        let ground = counted.plan.whereabouts(now, readings);
        let ground = ground.map(|ground| ground.seen_from(north));
        let here = ground.map(|ground| ground.here());
        let (cursor, is_dark) = (work.spot(plan.navigation()), is_dark(now));
        let on_name = (cursor == Some(Spot::Comment)).then(|| NameCursor {
            entry: work.comment(),
            is_dark,
        });
        let with_north = ground.map(|ground| (ground.here(), ground.east.valid()));
        let mut list = Self::of(plan, north, here, cursor, is_dark);
        if let Some(ListCursor {
            on: CursorOn::Altitude(entry),
            ..
        }) = &mut list.cursor
        {
            *entry = work.altitude();
        }
        Self {
            window: work.window(with_north, is_dark),
            menu: work.menu(),
            on_name,
            ..list
        }
    }

    /// The list as it stands with the aircraft `here`. As far as the list goes on above and below, the
    /// active leg stands in the middle: so it does in two figures, and that it always does is assumed. From
    /// there it moves no further than the cursor needs it to, which is assumed too.
    pub(crate) fn of(
        plan: &FlightPlan,
        north: North,
        here: Placed<Here>,
        cursor: Option<Spot>,
        is_dark: bool,
    ) -> Self {
        let navigation = plan.navigation();
        let variation = north.everywhere(plan.variation);
        let comment = *plan.comment();
        let plan = navigation.plan();
        let line_of = |place: usize| kinds(navigation).position(|kind| kind == Kind::Leg(place));
        let active = navigation.active_place().and_then(|place| {
            let from = navigation.active()?.from_leg().and_then(|id| {
                plan.legs()
                    .iter()
                    .position(|leg| leg.id() == id)
                    .and_then(line_of)
            });
            Some(ActiveLines {
                from,
                to: line_of(place)?,
            })
        });
        let all = kinds(navigation).count();
        let half = LINES.saturating_sub(1) / 2;
        let above = active.map_or(0, |active| active.to.saturating_sub(half));
        let above = above.min(all.saturating_sub(LINES));
        let name = cursor.map(Spot::at_name);
        let is_there = |kind: Kind| name.is_some() && spot(navigation, kind) == name;
        let line = kinds(navigation).position(is_there);
        let on = match cursor {
            Some(Spot::Altitude(_)) => CursorOn::Altitude(None),
            _ => CursorOn::Name,
        };
        let cursor = line.map(|line| ListCursor { line, on, is_dark });
        let above = line.map_or(above, |line| {
            // With the last line on which it can stand those below come too, as nothing else would show them.
            let mut below = kinds(navigation).skip(line.saturating_add(1));
            let is_last = !below.any(|kind| spot(navigation, kind).is_some());
            let lowest = if is_last { all } else { line.saturating_add(1) };
            above.max(lowest.saturating_sub(LINES)).min(line)
        });

        let mut lines = [None; LINES];
        for (line, kind) in lines.iter_mut().zip(kinds(navigation).skip(above)) {
            *line = Some(match kind {
                Kind::Heading(part) => heading(navigation, part),
                Kind::Room(_) => Line::Room,
                Kind::Leg(place) => Line::Point(point(navigation, place, here, variation)),
            });
        }
        Self {
            name: PlanName {
                comment,
                ends: ends(plan),
            },
            lines,
            procedures: KINDS.map(|kind| plan.procedure(kind).copied()),
            above,
            all,
            active,
            on_name: None,
            cursor,
            window: None,
            menu: None,
        }
    }
}

/// The course of the leg at `place` as the list shows it, with the aircraft `here`.
pub(crate) fn course(
    navigation: &Navigation,
    place: usize,
    here: Here,
    variation: Variation,
) -> Option<u16> {
    point(navigation, place, Placed::Measured(here), variation).course
}

/// The point at `place` of the plan.
fn point(navigation: &Navigation, place: usize, here: Placed<Here>, variation: Variation) -> Point {
    let plan = navigation.plan();
    let leg = plan.legs().get(place);
    let stands = match navigation.progress(place) {
        Some(Progress::Active) => Stands::Active,
        _ if place == 0 => Stands::First,
        Some(Progress::Behind) => Stands::Behind,
        Some(Progress::Next | Progress::Ahead) | None => Stands::Ahead,
    };
    let figures = plan.figures().nth(place).unwrap_or_default();
    // One that begins nowhere known has none. Only those of procedures can have a course by themselves.
    let course_from = |from: Option<LatLon>, course: Option<f64>| {
        let true_deg = course?;
        from_north(true_deg, (variation.0)(from?)?)
    };
    let (course, distance_nm) = match stands {
        Stands::First | Stands::Behind => (None, None),
        Stands::Active => {
            // As it is flown, which need not be from the point before.
            let flown = navigation.active();
            let (Placed::Measured(Here { at }) | Placed::Reckoned(Here { at })) = here;
            let course = flown.and_then(|flown| {
                // A place that is reckoned says no more here than how far off north is.
                let from = flown.from().or_else(|| flown.leg().known_end()).or(at);
                course_from(from, flown.figures().course_deg)
            });
            let left = here.map(|here| navigation.to_active(here).and_then(|left| left.nm));
            (course, left.transpose())
        }
        Stands::Ahead => {
            // From an altitude, or where the crew ends a leg, the aircraft goes on from somewhere near.
            let before = plan.legs().iter().take(place).rev();
            let from = before.filter_map(PlanLeg::known_end).next();
            let long = figures.nm.map(Placed::Measured);
            (course_from(from, figures.course_deg), long)
        }
    };
    Point {
        name: leg.map(LegName::of).unwrap_or_default(),
        stands,
        course,
        distance_nm,
        altitude: leg.map(PointAltitude::stored).unwrap_or_default(),
    }
}

#[cfg(test)]
pub(crate) mod tests;
