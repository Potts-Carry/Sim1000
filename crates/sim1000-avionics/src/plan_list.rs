// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The list of the active flight plan, of which a display shows so many lines at a time.
//!
//! Not here yet: procedures and airways, altitudes and the cursor.

use avionics_base::earth::{LatLon, wrap_360};
use avionics_base::memory::Ident;
use avionics_base::readings::{Bearing, Readings, UnitKind};
use avionics_base::time::Time;
use avionics_plan::{Here, Part, Progress};
use avionics_systems::selected::SelectedHeading;

use crate::flight_plan::{FlightPlan, Navigation, Variation};
use crate::unit::told;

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
    /// Its course where it begins, from magnetic north there, in whole degrees from 1 to 360. That it is
    /// not the north where the aircraft is, is assumed.
    pub course: Option<u16>,
    /// Its length in nautical miles; of the active one what is left of it.
    pub distance_nm: Option<f64>,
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
    /// The airports where the plan begins and ends, by which it is called.
    pub ends: [Option<Ident>; 2],
    /// The lines from the top. Below a list that is shorter there is nothing.
    pub lines: [Option<Line>; LINES],
    /// How many lines are above the first of them.
    pub above: usize,
    /// How many lines the whole list has.
    pub all: usize,
    /// The active leg. Its lines are counted from the first of the list, and need not be among those shown.
    pub active: Option<ActiveLines>,
}

/// What a line is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Heading(Part),
    Room,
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
            .chain(has_room.then_some(Kind::Room))
    })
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
fn magnetic(true_deg: f64, east_deg: f64) -> Option<u16> {
    let degrees = Bearing(wrap_360(true_deg - east_deg));
    SelectedHeading::next_to(degrees).map(SelectedHeading::degrees)
}

impl<const LINES: usize> PlanList<LINES> {
    /// The list at `now`, by what the sensors say.
    pub(crate) fn now(plan: &FlightPlan, readings: &Readings<'_>, now: Time) -> Self {
        let position = told(readings.position, UnitKind::SatelliteReceiver, 1, now);
        let here = Here {
            at: position.place(),
        };
        Self::of(plan, here)
    }

    /// The list as it stands with the aircraft `here`. As far as the list goes on above and below, the active leg stands in the middle: so it does in
    /// two figures, and that it always does is assumed.
    fn of(plan: &FlightPlan, here: Here) -> Self {
        let (navigation, variation) = (plan.navigation(), plan.variation);
        let plan = navigation.plan();
        let line_of = |place: usize| kinds(navigation).position(|kind| kind == Kind::Leg(place));
        let active = navigation.active_place().and_then(|place| {
            let is_direct = navigation.active()?.direct().is_some();
            let before = place.checked_sub(1).filter(|_| !is_direct);
            Some(ActiveLines {
                from: before.and_then(line_of),
                to: line_of(place)?,
            })
        });
        let all = kinds(navigation).count();
        let half = LINES.saturating_sub(1) / 2;
        let above = active.map_or(0, |active| active.to.saturating_sub(half));
        let above = above.min(all.saturating_sub(LINES));

        let mut lines = [None; LINES];
        for (line, kind) in lines.iter_mut().zip(kinds(navigation).skip(above)) {
            *line = Some(match kind {
                Kind::Heading(part) => heading(navigation, part),
                Kind::Room => Line::Room,
                Kind::Leg(place) => Line::Point(point(navigation, place, here, variation)),
            });
        }
        let ends = [plan.origin(), plan.destination()];
        Self {
            ends: ends.map(|end| end.map(|end| end.airport.ident)),
            lines,
            above,
            all,
            active,
        }
    }
}

/// The point at `place` of the plan.
fn point(navigation: &Navigation, place: usize, here: Here, variation: Variation) -> Point {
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
    let magnetic_from = |from: Option<LatLon>, course: Option<f64>| {
        let true_deg = course?;
        magnetic(true_deg, (variation.0)(from?)?)
    };
    let (course, distance_nm) = match stands {
        Stands::First | Stands::Behind => (None, None),
        Stands::Active => {
            // As it is flown, which need not be from the point before.
            let flown = navigation.active();
            let course =
                flown.and_then(|flown| magnetic_from(flown.from(), flown.figures().course_deg));
            let left = navigation.to_active(here).and_then(|left| left.nm);
            (course, left)
        }
        Stands::Ahead => {
            let before = place
                .checked_sub(1)
                .and_then(|place| plan.legs().get(place));
            let from = before.and_then(|leg| leg.known_end());
            (magnetic_from(from, figures.course_deg), figures.nm)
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
