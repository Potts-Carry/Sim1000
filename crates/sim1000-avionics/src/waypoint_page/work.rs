// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the display remembers of the pages, and what they show at every step.

use avionics_base::earth::LatLon;
use avionics_base::navdata::{NavDb, RunwayLights};

use super::facts::{Part, facts, nearest_airport};
use super::{
    AirportFacts, Cursor, Facts, ShownRunway, Sort, VIEW_DESTINATION, WaypointPage, planned,
};
use crate::deck::Given;
use crate::engine_strip::{is_dark, is_turning};
use crate::flight_plan::FlightPlan;
use crate::flight_plan::reckoned::Whereabouts;
use crate::navigation_status::Ahead;
use crate::setup::North;
use crate::waypoint::{Confirmed, Duplicates, Field, Found, Index, Search, Waypoint};

mod knobs;

/// So far the aircraft goes until its airport is looked for again after none was found, in nautical miles.
/// Basis: assumed.
const AGAIN_NM: f64 = 1.0;

/// A waypoint that the crew has chosen.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Choice {
    waypoint: Waypoint,
    /// In place of which airport of the flight plan. It stays until the plan has another one for the page.
    instead_of: Option<LatLon>,
}

/// What is being entered, and what has been found for it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Entered {
    search: Search,
    found: Option<Found>,
}

/// What is remembered while the cursor is on.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct WorkCursor {
    at: Cursor,
    /// The field of the waypoint on which it stands while nothing is being entered.
    field: Field,
    entered: Option<Entered>,
}

/// What a page has now.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Open {
    sort: Sort,
    /// Of which waypoint and which part of it the facts are, and by which north.
    of: Option<(Waypoint, Part, North)>,
    facts: Option<Facts>,
    /// They could not be read, and the crew has not been told so yet.
    is_to_tell: bool,
}

/// What the display remembers of its pages.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Work {
    choices: [Option<Choice>; Sort::ALL.len()],
    open: Option<Open>,
    /// The airport where the aircraft was when the page was opened.
    around: Option<Waypoint>,
    /// Where the aircraft was when that was looked for last.
    asked_at: Option<LatLon>,
    part: Part,
    cursor: Option<WorkCursor>,
    duplicates: Option<Duplicates>,
    is_unreadable: bool,
}

impl Open {
    const fn airport(&self) -> Option<&AirportFacts> {
        match &self.facts {
            Some(Facts::Airport(airport)) => Some(airport),
            _ => None,
        }
    }

    fn runway(&self) -> Option<&ShownRunway> {
        self.airport()?.runway.as_ref()
    }

    fn has_piloted_lights(&self) -> bool {
        let lights = self.runway().map(|runway| runway.lights);
        matches!(lights, Some(RunwayLights::Piloted(_)))
    }

    /// The last of the frequencies, counted from the first. A VOR has one, and a beacon none for a radio.
    fn last_frequency(&self) -> Option<usize> {
        let (waypoint, ..) = self.of?;
        if self.sort == Sort::Vor {
            return waypoint.khz().map(|_| 0);
        }
        self.airport()?.all.checked_sub(1)
    }

    /// The frequency at the cursor.
    fn frequency(&self, at: Cursor) -> Option<u32> {
        match at {
            Cursor::Waypoint | Cursor::Runway => None,
            Cursor::Lights => match self.runway()?.lights {
                RunwayLights::Piloted(khz) => Some(khz),
                _ => None,
            },
            Cursor::Frequency(_) if self.sort == Sort::Vor => self.of?.0.khz(),
            Cursor::Frequency(place) => {
                let airport = self.airport()?;
                let line = place.checked_sub(airport.above)?;
                Some(airport.frequencies.get(line)?.as_ref()?.khz)
            }
        }
    }

    /// Whether the cursor can stand there.
    fn has(&self, at: Cursor) -> bool {
        match at {
            Cursor::Waypoint => true,
            Cursor::Runway => self.runway().is_some(),
            Cursor::Lights => self.has_piloted_lights(),
            Cursor::Frequency(place) => self.last_frequency().is_some_and(|last| place <= last),
        }
    }
}

impl Work {
    /// The page was left: the cursor and what is being entered go with it.
    const fn leave(&mut self) {
        self.open = None;
        self.around = None;
        self.asked_at = None;
        self.drop_cursor();
        self.part = Part::FIRST;
    }

    /// The cursor goes with what is not confirmed.
    pub(crate) const fn drop_cursor(&mut self) {
        self.cursor = None;
        self.duplicates = None;
        self.is_unreadable = false;
    }

    /// What is entered or asked and is not confirmed goes, because a window opens over the page. The cursor stays.
    /// Basis: assumed.
    pub(crate) fn drop_unconfirmed(&mut self) {
        let cursor = self.cursor.map(|cursor| WorkCursor {
            entered: None,
            ..cursor
        });
        self.drop_cursor();
        self.cursor = cursor;
    }

    /// Whether the key that enters belongs to the page: with the cursor, and for what the page says without one.
    pub(crate) const fn is_to_enter(&self) -> bool {
        self.has_cursor() || self.is_unreadable
    }

    /// Whether the knobs belong to the page.
    pub(crate) const fn has_cursor(&self) -> bool {
        self.cursor.is_some()
    }

    /// The frequency at the cursor, in kilohertz.
    pub(crate) fn frequency(&self) -> Option<u32> {
        self.open.as_ref()?.frequency(self.cursor?.at)
    }

    /// Pushes the knob: the cursor comes, or goes with what was not confirmed.
    pub(crate) fn push(&mut self) {
        let had = self.has_cursor();
        self.drop_cursor();
        self.cursor = (self.open.is_some() && !had).then(WorkCursor::default);
    }

    /// The waypoint of the page that is open, which is not one that is being entered.
    pub(crate) fn chosen(&self, plan: &FlightPlan, database: &dyn NavDb) -> Option<Waypoint> {
        let open = self.open.as_ref()?;
        let planned = planned(open.sort, plan);
        let choice = self.choices.get(open.sort as usize)?.as_ref();
        let choice = choice.filter(|choice| choice.instead_of == planned.map(|point| point.at));
        let of_the_plan = || {
            let planned = planned?;
            // While it is the one that is shown it need not be asked for again.
            let shown = open.of.map(|(waypoint, ..)| waypoint);
            let shown = shown.filter(|it| (it.ident, it.at) == (planned.ident, planned.at));
            Some(shown.unwrap_or_else(|| Waypoint::of_the_database(planned, database)))
        };
        choice
            .map(|choice| choice.waypoint)
            .or_else(of_the_plan)
            .or(self.around)
    }

    /// Takes this waypoint for the page that is open.
    pub(crate) fn choose(&mut self, waypoint: Waypoint, plan: &FlightPlan) {
        let Some(sort) = self.open.as_ref().map(|open| open.sort) else {
            return;
        };
        if let Some(choice) = self.choices.get_mut(sort as usize) {
            *choice = Some(Choice {
                waypoint,
                instead_of: planned(sort, plan).map(|point| point.at),
            });
        }
        self.duplicates = None;
        if let Some(cursor) = &mut self.cursor {
            cursor.entered = None;
        }
    }

    /// Forgets the airport that was chosen in the place of one of the flight plan as soon as the plan has
    /// another one, also while no page is open: it does not come back with the first.
    fn forget_replaced(&mut self, plan: &FlightPlan) {
        let planned = planned(Sort::Airport, plan).map(|point| point.at);
        if let Some(choice) = self.choices.get_mut(Sort::Airport as usize) {
            *choice = choice.filter(|choice| choice.instead_of == planned);
        }
    }

    /// Whether the plan has an airport at its end, which the menu can show.
    pub(crate) fn offers(&self, label: &str, plan: &FlightPlan) -> bool {
        let is_airport = self.open.is_some_and(|open| open.sort == Sort::Airport);
        label == VIEW_DESTINATION && is_airport && plan.destination().is_some()
    }

    /// Shows the airport at the end of the plan. What is being entered goes, which is assumed.
    pub(crate) fn view_destination(&mut self, plan: &FlightPlan, database: &dyn NavDb) {
        if let Some(end) = plan.destination() {
            self.choose(Waypoint::of_the_database(end, database), plan);
        }
    }

    /// Confirms: the waypoint that is highlighted among several, or what is being entered. An identifier that
    /// no waypoint of this kind has is not accepted, which is assumed. Where the database cannot be read it may
    /// have one, and the crew is told so.
    pub(crate) fn enter(&mut self, index: Index<'_>, plan: &FlightPlan) {
        let Some(sort) = self.open.as_ref().map(|open| open.sort) else {
            return;
        };
        if core::mem::take(&mut self.is_unreadable) {
            return;
        }
        if let Some(all) = self.duplicates.take() {
            if let Some(chosen) = all.chosen() {
                self.choose(*chosen, plan);
            }
            return;
        }
        let Some(Entered { search, found }) = self.cursor.and_then(|cursor| cursor.entered) else {
            return;
        };
        let index = index.of(sort.kind());
        if !search.is_by_ident() {
            match found {
                Some(found) => self.choose(found.waypoint, plan),
                None => self.is_unreadable = search.may_be_there(index),
            }
            return;
        }
        match index.confirm(search.ident.ident(), found.as_ref()) {
            Confirmed::It(waypoint) => self.choose(waypoint, plan),
            Confirmed::Several(all) => self.duplicates = Some(all),
            Confirmed::Another(found) => {
                if let Some(cursor) = &mut self.cursor {
                    let found = Some(found);
                    cursor.entered = Some(Entered { search, found });
                }
            }
            Confirmed::Unreadable => self.is_unreadable = true,
            Confirmed::Nobody => {}
        }
    }

    /// Takes back: what stands over the page closes, and otherwise what is being entered goes.
    pub(crate) fn clear(&mut self) {
        let was_told = core::mem::take(&mut self.is_unreadable);
        if !was_told
            && self.duplicates.take().is_none()
            && let Some(cursor) = &mut self.cursor
        {
            cursor.entered = None;
        }
    }

    /// Goes on with the page that has this title, if it is one of these. What the database has on its waypoint
    /// is asked again only when that is another one, or another part of it is shown: a host hands the same
    /// database over for as long as the page is open.
    pub(crate) fn follow(
        &mut self,
        title: &str,
        given: Given<'_>,
        plan: &FlightPlan,
        north: North,
    ) {
        let Given {
            now,
            readings,
            database,
        } = given;
        self.forget_replaced(plan);
        let Some(sort) = Sort::of(title) else {
            self.leave();
            return;
        };
        if self.open.is_none_or(|open| open.sort != sort) {
            self.leave();
            self.open = Some(Open {
                sort,
                of: None,
                facts: None,
                is_to_tell: false,
            });
        }
        let at = plan.whereabouts(now, readings).either().at;
        let at = at.filter(|_| sort == Sort::Airport && is_turning(readings, now));
        // While the crew or the plan has one it is not shown, and the crew is not told that it cannot be read.
        let is_wanted = |at: &LatLon| self.is_to_ask(*at) && self.chosen(plan, database).is_none();
        if let Some(at) = at.filter(is_wanted) {
            // Once is enough while a page is open.
            let is_first = self.asked_at.replace(at).is_none();
            let near = nearest_airport(at, database);
            self.is_unreadable |= is_first && near.is_err();
            let near = near.unwrap_or_default();
            self.around = near.map(|airport| Waypoint::of_the_database(&airport, database));
        }
        let shown = match self.cursor.and_then(|cursor| cursor.entered) {
            Some(entered) => entered.found.map(|found| found.waypoint),
            None => self.chosen(plan, database),
        };
        let Some(open) = &mut self.open else {
            return;
        };
        let is_another = open.of.map(|(waypoint, ..)| waypoint) != shown;
        if is_another {
            self.part = Part::default();
        }
        let of = shown.map(|waypoint| (waypoint, self.part, north));
        if open.of != of {
            open.of = of;
            let variation = (plan.variation, north);
            let read = of.map(|(waypoint, part, _)| facts(&waypoint, part, database, variation));
            let read = read.unwrap_or(Ok(None));
            open.is_to_tell = read.is_err();
            open.facts = read.unwrap_or_default();
        }
        if let Some(cursor) = &mut self.cursor
            && (!open.has(cursor.at) || is_another && cursor.at != Cursor::Waypoint)
        {
            // It does not stay on a line of the airport before.
            *cursor = WorkCursor::default();
        }
        // While letters are entered every waypoint on the way would be told.
        let is_entering = self.cursor.is_some_and(|cursor| cursor.entered.is_some());
        if !is_entering && core::mem::take(&mut open.is_to_tell) {
            self.is_unreadable = true;
        }
    }

    /// Whether to look for the airport around the aircraft, which is `at` this place: once while a page is
    /// open, and when there was none only after some way.
    fn is_to_ask(&self, at: LatLon) -> bool {
        let is_far = |asked: LatLon| asked.distance_nm(at) >= AGAIN_NM;
        self.around.is_none() && self.asked_at.is_none_or(is_far)
    }

    /// What the page shows, if one of these is open.
    pub(crate) fn page(
        &self,
        given: Given<'_>,
        plan: &FlightPlan,
        north: North,
    ) -> Option<WaypointPage> {
        let Given {
            now,
            readings,
            database,
        } = given;
        let open = self.open.as_ref()?;
        let entered = self.cursor.and_then(|cursor| cursor.entered);
        let waypoint = match entered {
            Some(entered) => entered.found.map(|found| found.waypoint),
            None => self.chosen(plan, database),
        };
        let field = self.cursor.map(|cursor| cursor.field);
        let whole = || {
            let ident = waypoint.map(|waypoint| waypoint.ident);
            Search::whole(ident).in_field(field.unwrap_or_default())
        };
        let highlighted = self.duplicates.as_ref().and_then(Duplicates::chosen);
        let to = highlighted.copied().or(waypoint);
        let straight = |ground: Whereabouts| {
            let ground = ground.seen_from(north);
            to.map(|to| Ahead::straight(to.at, ground.here(), ground.east.valid()))
        };
        let way = plan.whereabouts(now, readings).map(straight);
        Some(WaypointPage {
            sort: open.sort,
            waypoint,
            search: entered.map_or_else(whole, |entered| entered.search),
            facts: open.facts,
            offset: open
                .airport()
                .and_then(|airport| airport.offset(readings, now)),
            way: way.transpose().unwrap_or_default(),
            cursor: self.cursor.map(|cursor| cursor.at),
            is_dark: is_dark(now),
            duplicates: self.duplicates,
            is_unreadable: self.is_unreadable,
        })
    }
}
