// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The list of the active flight plan, of which a display shows so many lines at a time.
//!
//! Not here yet: procedures and airways, altitudes, the cursor, and the course of any leg but the active
//! one, which needs the magnetic variation at that leg.

use avionics_base::earth::wrap_360;
use avionics_base::memory::Ident;
use avionics_base::readings::{Bearing, Readings, UnitKind};
use avionics_base::time::Time;
use avionics_plan::{Here, Part, Progress};
use avionics_systems::selected::SelectedHeading;

use crate::flight_plan::Navigation;
use crate::unit::{told, variation};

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
    /// Its course from magnetic north, in whole degrees from 1 to 360.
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
    pub(crate) fn now(navigation: &Navigation, readings: &Readings<'_>, now: Time) -> Self {
        let position = told(readings.position, UnitKind::SatelliteReceiver, 1, now);
        let here = Here {
            at: position.place(),
        };
        let east = variation(readings, now).valid();
        Self::of(navigation, here, east.map(|east| east.0))
    }

    /// The list as it stands with the aircraft `here`, where magnetic north lies so many degrees to the
    /// east. As far as the list goes on above and below, the active leg stands in the middle: so it does in
    /// two figures, and that it always does is assumed.
    fn of(navigation: &Navigation, here: Here, east_deg: Option<f64>) -> Self {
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
                Kind::Leg(place) => Line::Point(point(navigation, place, here, east_deg)),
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
fn point(navigation: &Navigation, place: usize, here: Here, east_deg: Option<f64>) -> Point {
    let plan = navigation.plan();
    let leg = plan.legs().get(place);
    let stands = match navigation.progress(place) {
        Some(Progress::Active) => Stands::Active,
        _ if place == 0 => Stands::First,
        Some(Progress::Behind) => Stands::Behind,
        Some(Progress::Next | Progress::Ahead) | None => Stands::Ahead,
    };
    let figures = plan.figures().nth(place).unwrap_or_default();
    let (course, distance_nm) = match stands {
        Stands::First | Stands::Behind => (None, None),
        Stands::Active => {
            // As it is flown, which need not be from the point before.
            let flown = navigation.active().map(|active| active.figures());
            let course = flown.and_then(|flown| flown.course_deg).zip(east_deg);
            let left = navigation.to_active(here).and_then(|left| left.nm);
            let course = course.and_then(|(course, east)| magnetic(course, east));
            (course, left)
        }
        // The variation there is not known, and that here must not stand in for it.
        Stands::Ahead => (None, figures.nm),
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
