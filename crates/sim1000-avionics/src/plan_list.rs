// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The list of the active flight plan, of which a display shows so many lines at a time.
//!
//! Not here yet: procedures and airways, and altitudes. The cursor stands on no heading, and not where
//! the plan begins and ends while it has no airport there: nothing here knows one yet.

use avionics_base::earth::{LatLon, wrap_360};
use avionics_base::memory::Ident;
use avionics_base::readings::{Bearing, Readings};
use avionics_base::time::Time;
use avionics_plan::{Here, Part, Progress};
use avionics_systems::selected::SelectedHeading;

use crate::dead_reckoning::Placed;
use crate::engine_strip::{Counted, is_dark};
use crate::flight_plan::{FlightPlan, Navigation, Variation};
use crate::menu::Menu;
use crate::plan_comment::CommentEntry;
use crate::plan_work::{PlanWindow, PlanWork, Spot};
use crate::setup::North;
use crate::stored_plans::PlanName;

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
    /// Its name. None where the leg ends at no point.
    pub ident: Option<Ident>,
    /// How the leg stands.
    pub stands: Stands,
    /// Its course where it begins, from the north of the display, in whole degrees from 1 to 360. That it is
    /// the magnetic north there, and not the one where the aircraft is, is assumed.
    pub course: Option<u16>,
    /// Its length in nautical miles; of the active one what is left of it.
    pub distance_nm: Option<Placed<f64>>,
}

/// A line of the list.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Line {
    /// Above the points of a part.
    Heading {
        /// What the part is called.
        name: &'static str,
        /// The airport there.
        airport: Option<Ident>,
        /// Its runway, where one is chosen.
        runway: Option<Ident>,
    },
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
    /// What the plan is called: the active one by the airports where it begins and ends.
    pub name: PlanName,
    /// The lines from the top. Below a list that is shorter there is nothing.
    pub lines: [Option<Line>; LINES],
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
    /// It is in the dark half of its flashing.
    pub is_dark: bool,
}

/// What a line is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Heading(Part),
    Room(Part),
    /// The leg at this place of the plan.
    Leg(usize),
}

/// The three parts that are always there. One without points has a line in which to enter one, and the
/// middle one always has it.
const PARTS: [Part; 3] = [Part::Origin, Part::Enroute, Part::Destination];

/// Which lines there are, from the top.
fn kinds(navigation: &Navigation) -> impl Iterator<Item = Kind> {
    PARTS.into_iter().flat_map(|part| {
        let places = navigation.plan().places(part);
        let has_room = places.is_empty() || part == Part::Enroute;
        core::iter::once(Kind::Heading(part))
            .chain(places.map(Kind::Leg))
            .chain(has_room.then_some(Kind::Room(part)))
    })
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
        Kind::Heading(_) => None,
    }
}

/// Every line on which the cursor can stand, from the top.
pub(crate) fn spots(navigation: &Navigation) -> impl Iterator<Item = Spot> {
    kinds(navigation).filter_map(|kind| spot(navigation, kind))
}

/// The line above the points of `part`.
fn heading(navigation: &Navigation, part: Part) -> Line {
    let (name, end) = match part {
        Part::Origin => ("Origin", navigation.plan().origin()),
        Part::Destination => ("Destination", navigation.plan().destination()),
        _ => ("Enroute", None),
    };
    let runway = end.and_then(|end| end.runway.as_ref());
    Line::Heading {
        name,
        airport: end.map(|end| end.airport.ident),
        runway: runway.map(|runway| runway.ident),
    }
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
        Self {
            window: work.window(with_north, is_dark),
            menu: work.menu(),
            on_name,
            ..Self::of(plan, north, here, cursor, is_dark)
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
        let is_there = |kind: Kind| cursor.is_some() && spot(navigation, kind) == cursor;
        let line = kinds(navigation).position(is_there);
        let cursor = line.map(|line| ListCursor { line, is_dark });
        let above = line.map_or(above, |line| {
            let least = line.saturating_add(1).saturating_sub(LINES);
            above.max(least).min(line)
        });

        let mut lines = [None; LINES];
        for (line, kind) in lines.iter_mut().zip(kinds(navigation).skip(above)) {
            *line = Some(match kind {
                Kind::Heading(part) => heading(navigation, part),
                Kind::Room(_) => Line::Room,
                Kind::Leg(place) => Line::Point(point(navigation, place, here, variation)),
            });
        }
        let ends = [plan.origin(), plan.destination()];
        Self {
            name: PlanName {
                comment,
                ends: ends.map(|end| end.map(|end| end.airport.ident)),
            },
            lines,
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
            let before = place
                .checked_sub(1)
                .and_then(|place| plan.legs().get(place));
            let from = before.and_then(|leg| leg.known_end());
            let long = figures.nm.map(Placed::Measured);
            (course_from(from, figures.course_deg), long)
        }
    };
    Point {
        ident: leg.and_then(|leg| leg.ends_at()).map(|point| point.ident),
        stands,
        course,
        distance_nm,
    }
}

#[cfg(test)]
pub(crate) mod tests;
