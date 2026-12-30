// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the display remembers of the page that is open, and what the knob and the keys do there.

use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_base::time::Time;

use super::airspaces::{self, AirspacesPage};
use super::facts::{Sight, selected};
use super::frequencies::FrequenciesState;
use super::{AIRSPACES, APPROACHES, Cursor, FREQUENCIES, Nearby, NearestPage, Selected, Sort};
use crate::deck::Given;
use crate::engine_strip::{Counted, is_dark};
use crate::nearest::{Nearest, Wanted};
use crate::setup::North;
use crate::waypoint::Waypoint;
use crate::waypoint_page::{AirportFacts, Facts};

/// The page that is open, if it is one of these. Basis: assumed that it begins with the nearest waypoint each time.
#[expect(
    clippy::large_enum_variant,
    reason = "nothing here allocates, and there is one of these for each display"
)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) enum Work {
    #[default]
    Closed,
    Waypoints(Open),
    Frequencies(FreqOpen),
    Airspaces(airspaces::Open),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Open {
    sort: Sort,
    list: Nearest,
    /// Of which waypoint and which part of it `selected` is, and by which north.
    of: Option<(Ident, LatLon, Sight, North)>,
    selected: Option<Selected>,
    sight: Sight,
    cursor: Option<Cursor>,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct FreqOpen {
    frequencies: FrequenciesState,
    cursor: Option<Cursor>,
}

impl Work {
    /// Goes on with the aircraft where it is now, on the page with this title.
    pub(crate) fn follow(&mut self, title: &str, given: Given<'_>, counted: &Counted) {
        let sort = Sort::of(title);
        let is_open = match self {
            Self::Closed => sort.is_none() && title != AIRSPACES,
            Self::Waypoints(open) => sort == Some(open.sort),
            Self::Frequencies(_) => sort == Some(Sort::Frequencies),
            Self::Airspaces(_) => title == AIRSPACES,
        };
        if !is_open {
            *self = match sort {
                Some(Sort::Frequencies) => Self::Frequencies(FreqOpen::new()),
                Some(sort) => Self::Waypoints(Open::new(sort)),
                None if title == AIRSPACES => Self::Airspaces(airspaces::Open::new()),
                None => Self::Closed,
            };
        }
        match self {
            Self::Closed => {}
            Self::Waypoints(open) => open.follow(given, counted),
            Self::Frequencies(open) => open.follow(given, counted),
            Self::Airspaces(open) => open.follow(given, counted),
        }
    }

    pub(crate) fn page(&self, now: Time) -> Option<Nearby> {
        match self {
            Self::Closed => None,
            Self::Waypoints(open) => Some(Nearby::Waypoints(open.page(now))),
            Self::Frequencies(open) => Some(Nearby::Waypoints(open.page(now))),
            Self::Airspaces(open) => Some(Nearby::Airspaces(AirspacesPage {
                is_dark: is_dark(now),
                ..open.page()
            })),
        }
    }

    /// Whether the knob belongs to the page.
    pub(crate) const fn has_cursor(&self) -> bool {
        match self {
            Self::Closed => false,
            Self::Waypoints(open) => open.cursor.is_some(),
            Self::Frequencies(open) => open.cursor.is_some(),
            Self::Airspaces(open) => open.has_cursor(),
        }
    }

    /// Pushes the knob: the cursor comes, or goes.
    pub(crate) fn push(&mut self) {
        match self {
            Self::Closed => {}
            Self::Waypoints(open) => {
                let is_wanted = open.cursor.is_none();
                open.put(is_wanted.then_some(Cursor::Waypoint));
            }
            Self::Frequencies(open) => open.push(),
            Self::Airspaces(open) => open.push(),
        }
    }

    /// Whether a softkey or an option of the menu can put the cursor somewhere now.
    pub(crate) fn offers(&self, label: &str) -> bool {
        match self {
            Self::Closed => false,
            Self::Waypoints(open) => Cursor::of(label).is_some_and(|to| open.has(to)),
            Self::Frequencies(open) => Cursor::of(label).is_some_and(|to| open.has(to)),
            Self::Airspaces(open) => open.offers(label),
        }
    }

    /// Puts the cursor where this softkey or this option of the menu has it. False: it has none here.
    pub(crate) fn go_to(&mut self, label: &str) -> bool {
        let offers = self.offers(label);
        match self {
            Self::Waypoints(open) if offers => open.put(Cursor::of(label)),
            Self::Frequencies(open) if offers => open.put(Cursor::of(label)),
            Self::Airspaces(open) if offers => open.go_to(label),
            _ => {}
        }
        offers
    }

    /// Turns the large ring of the knob: on to another waypoint, airspace, frequency or approach. The runway is for the
    /// small one alone.
    pub(crate) fn large(&mut self, clicks: i8) {
        match self {
            Self::Waypoints(open) if open.cursor == Some(Cursor::Runway) => {}
            _ => self.small(clicks),
        }
    }

    /// Turns the small ring, which does the same, and goes to another runway.
    pub(crate) fn small(&mut self, clicks: i8) {
        match self {
            Self::Closed => {}
            Self::Waypoints(open) => open.turn(clicks),
            Self::Frequencies(open) => open.turn(clicks),
            Self::Airspaces(open) => open.turn(clicks),
        }
    }

    /// Confirms, which goes on to the next waypoint or airspace. Elsewhere there is nothing to confirm yet.
    pub(crate) fn enter(&mut self) {
        match self {
            Self::Waypoints(open) if open.cursor == Some(Cursor::Waypoint) => open.turn(1),
            Self::Airspaces(open) => open.enter(),
            _ => {}
        }
    }

    /// The frequency at the cursor, kilohertz.
    pub(crate) fn frequency(&self) -> Option<u32> {
        match self {
            Self::Closed => None,
            Self::Waypoints(open) => match open.cursor {
                Some(Cursor::Frequency(place)) => open.frequency(place),
                _ => None,
            },
            Self::Frequencies(open) => {
                let (section, place) = open.cursor?.freq_section()?;
                open.frequencies.frequency(section, place)
            }
            Self::Airspaces(open) => open.frequency(),
        }
    }

    /// The waypoint that is selected.
    pub(crate) fn chosen(&self) -> Option<Waypoint> {
        match self {
            Self::Waypoints(open) => Some(open.selected?.waypoint),
            _ => None,
        }
    }
}

impl Open {
    fn new(sort: Sort) -> Self {
        Self {
            sort,
            list: Nearest::default(),
            of: None,
            selected: None,
            sight: Sight::default(),
            cursor: None,
        }
    }

    fn page(&self, now: Time) -> NearestPage {
        let mut list = self.list.list();
        if let Ok(lines) = &mut list.lines {
            let hidden = lines.iter_mut().skip(self.sort.lines());
            hidden.for_each(|line| *line = None);
        }
        NearestPage {
            sort: self.sort,
            list,
            selected: self.selected,
            frequencies: None,
            cursor: self.cursor,
            is_dark: is_dark(now),
        }
    }

    fn follow(&mut self, given: Given<'_>, counted: &Counted) {
        let Given {
            now,
            readings,
            database,
        } = given;
        let north = counted.setup.units.north;
        let ground = counted.plan.whereabouts(now, readings);
        let ground = ground.map(|ground| ground.seen_from(north));
        let wanted = match self.sort {
            Sort::Airports => Wanted::Airports(counted.setup.near_airports.criteria()),
            _ => Wanted::Points(self.sort.kind()),
        };
        let lines = self.sort.lines();
        self.list
            .follow(wanted, lines, ground, &counted.points, (database, now));
        let near = self.list.chosen().copied();
        let is_another =
            near.map(|near| (near.ident, near.at)) != self.of.map(|(ident, at, ..)| (ident, at));
        if is_another {
            self.sight = Sight::default();
        }
        let of = near.map(|near| (near.ident, near.at, self.sight, north));
        if self.of != of {
            self.of = of;
            let (points, variation) = (&counted.points, (counted.plan.variation, north));
            self.selected =
                near.map(|near| selected(&near, self.sight, database, points, variation));
        }
        // Where its place has gone the cursor falls back to the list, and without a waypoint it goes: the knob would
        // lead nowhere.
        let places = [self.cursor, Some(Cursor::Waypoint)];
        let mut there = places.into_iter().flatten().filter(|at| self.has(*at));
        self.cursor = self.cursor.and_then(|_| there.next());
    }

    fn airport(&self) -> Option<&AirportFacts> {
        match &self.selected.as_ref()?.facts {
            Some(Facts::Airport(airport)) => Some(airport),
            _ => None,
        }
    }

    /// How many frequencies there are. A VOR has one, and the page of the beacons has no key that leads to theirs.
    fn frequencies(&self) -> usize {
        let of_a_range = || self.selected?.waypoint.khz();
        self.airport().map_or_else(
            || usize::from(of_a_range().is_some()),
            |airport| airport.all,
        )
    }

    fn approaches(&self) -> usize {
        let list = self.selected.and_then(|selected| selected.approaches);
        list.map_or(0, |list| list.all)
    }

    fn runways(&self) -> usize {
        let runway = self.airport().and_then(|airport| airport.runway);
        runway.map_or(0, |runway| runway.all)
    }

    fn frequency(&self, place: usize) -> Option<u32> {
        let Some(airport) = self.airport() else {
            return self.selected?.waypoint.khz();
        };
        let line = place.checked_sub(airport.above)?;
        Some(airport.frequencies.get(line)?.as_ref()?.khz)
    }

    /// Whether the cursor can stand there. That there is nothing to choose where there is one runway alone is derived
    /// from 02177-03b#fig-5-29 and #fig-4-12, which have the key and the option in the dark then.
    fn has(&self, at: Cursor) -> bool {
        match at {
            Cursor::Waypoint => self.list.chosen().is_some(),
            Cursor::Runway => self.runways() > 1,
            Cursor::Frequency(place) => place < self.frequencies(),
            Cursor::Approach(place) => place < self.approaches(),
            Cursor::Artcc(_) | Cursor::Fss(_) | Cursor::Wx(_) => false,
        }
    }

    /// Puts the cursor there. The waypoint that is selected then stays so when another one comes nearer.
    fn put(&mut self, to: Option<Cursor>) {
        self.cursor = to;
        if to.is_some() {
            self.list.hold();
        }
        self.scroll();
    }

    fn turn(&mut self, clicks: i8) {
        let moved = |place: usize, all: usize| {
            let last = all.saturating_sub(1);
            place.saturating_add_signed(isize::from(clicks)).min(last)
        };
        match self.cursor {
            Some(Cursor::Waypoint) => {
                self.list.turn(clicks);
            }
            Some(Cursor::Runway) => {
                self.sight.runway = moved(self.sight.runway, self.runways());
            }
            Some(Cursor::Frequency(place)) => {
                let to = moved(place, self.frequencies());
                self.cursor = Some(Cursor::Frequency(to));
            }
            Some(Cursor::Approach(place)) => {
                let to = moved(place, self.approaches());
                self.cursor = Some(Cursor::Approach(to));
            }
            Some(Cursor::Artcc(_) | Cursor::Fss(_) | Cursor::Wx(_)) | None => {}
        }
        self.scroll();
    }

    /// What is at the cursor is in sight.
    fn scroll(&mut self) {
        let shown = |above: usize, lines: usize, place: usize| {
            let lowest = place.saturating_add(1).saturating_sub(lines);
            above.clamp(lowest, place)
        };
        let sight = &mut self.sight;
        match self.cursor {
            Some(Cursor::Frequency(place)) => {
                sight.frequencies = shown(sight.frequencies, FREQUENCIES, place);
            }
            Some(Cursor::Approach(place)) => {
                sight.approaches = shown(sight.approaches, APPROACHES, place);
            }
            Some(
                Cursor::Waypoint
                | Cursor::Runway
                | Cursor::Artcc(_)
                | Cursor::Fss(_)
                | Cursor::Wx(_),
            )
            | None => {}
        }
    }
}

impl FreqOpen {
    fn new() -> Self {
        Self::default()
    }

    fn page(&self, now: Time) -> NearestPage {
        NearestPage {
            sort: Sort::Frequencies,
            list: Nearest::default().list(),
            selected: None,
            frequencies: Some(self.frequencies.page()),
            cursor: self.cursor,
            is_dark: is_dark(now),
        }
    }

    fn follow(&mut self, given: Given<'_>, counted: &Counted) {
        let north = counted.setup.units.north;
        let ground = counted.plan.whereabouts(given.now, given.readings);
        let ground = ground.map(|ground| ground.seen_from(north));
        self.frequencies.follow(ground, (given.database, given.now));
        if let Some((section, place)) = self.cursor.and_then(Cursor::freq_section) {
            if let Some(at) = self.frequencies.held_place(section) {
                self.cursor = Some(Cursor::of_section(section, at));
                self.frequencies.scroll_to(section, at);
            } else if place < self.frequencies.count(section) {
                self.cursor = Some(Cursor::of_section(section, place));
                self.frequencies.hold(section, place);
                self.frequencies.scroll_to(section, place);
            } else {
                self.cursor = None;
                self.frequencies.clear_hold();
            }
        }
    }

    fn push(&mut self) {
        let next = if self.cursor.is_some() {
            None
        } else {
            self.frequencies
                .first_non_empty()
                .map(|section| Cursor::of_section(section, 0))
        };
        self.put(next);
    }

    fn has(&self, at: Cursor) -> bool {
        at.freq_section()
            .is_some_and(|(section, place)| place < self.frequencies.count(section))
    }

    fn put(&mut self, to: Option<Cursor>) {
        self.cursor = to;
        match to.and_then(Cursor::freq_section) {
            Some((section, place)) => {
                self.frequencies.hold(section, place);
                self.frequencies.scroll_to(section, place);
            }
            None => self.frequencies.clear_hold(),
        }
    }

    fn turn(&mut self, clicks: i8) {
        if let Some((section, place)) = self.cursor.and_then(Cursor::freq_section) {
            let last = self.frequencies.count(section).saturating_sub(1);
            let to = place.saturating_add_signed(isize::from(clicks)).min(last);
            self.cursor = Some(Cursor::of_section(section, to));
            self.frequencies.hold(section, to);
            self.frequencies.scroll_to(section, to);
        }
    }
}
