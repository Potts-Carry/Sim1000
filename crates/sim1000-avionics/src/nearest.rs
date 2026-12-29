// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The waypoints around the aircraft, the nearest first.
//!
//! The database is asked again only when the aircraft has gone some way, the crew wants others or it could not be
//! read. In between every step works out the way to each waypoint and puts them in order.

use core::ops::ControlFlow;
use core::time::Duration;

use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_base::navdata::{
    Airport, AirportCriteria, Ended, Found, NEAREST_NM, NavDb, NavDbError, NavPoint, PointKind,
    WantedSurface,
};
use avionics_base::time::Time;

use crate::dead_reckoning::Placed;
use crate::flight_plan::reckoned::Whereabouts;
use crate::navigation_status::Ahead;
use crate::user_points::{UserPoint, UserPoints};
use crate::waypoint::{Sign, sent_by};

mod landing;

pub use landing::{Approach, Landing, Talk};

/// So many waypoints a list has at most: 02177-03b#s5-3-nearest-waypoints.
pub const MOST: usize = 25;

/// So far the aircraft goes until the database is asked again, in nautical miles. Basis: assumed. One that is
/// not in the list yet comes into it by so much too late at most.
const AGAIN_NM: f64 = 1.0;
/// So long a database that could not be read is left alone. Basis: assumed.
const AGAIN: Duration = Duration::from_secs(1);

/// The airports that are listed until the crew sets something else: 02177-03b#s5-3-nearest-airport. That
/// private ones are among them and heliports are not is assumed.
pub(crate) const WANTED: AirportCriteria = AirportCriteria {
    surface: WantedSurface::HardOnly,
    runway_ft: 3_000.0,
    private: true,
    heliports: false,
};

/// Which waypoints are listed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Wanted {
    /// Airports, and which.
    Airports(AirportCriteria),
    /// Those of a kind, those of the crew among them.
    Points(PointKind),
}

impl Wanted {
    const fn kind(&self) -> PointKind {
        match self {
            Self::Airports(_) => PointKind::Airport,
            Self::Points(kind) => *kind,
        }
    }
}

/// A waypoint near the aircraft.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Near {
    /// Its identifier.
    pub ident: Ident,
    /// Where it is.
    pub at: LatLon,
    /// Its sign.
    pub sign: Sign,
    /// What a crew that wants to land there needs first. An airport alone has it.
    pub landing: Option<Landing>,
    /// The way to it from the aircraft.
    pub way: Ahead,
}

impl Near {
    fn of(point: &NavPoint, sign: Sign, landing: Option<Landing>) -> Self {
        Self {
            ident: point.ident,
            at: point.at,
            sign,
            landing,
            way: Ahead::default(),
        }
    }

    fn airport(airport: &Airport<'_>, database: &dyn NavDb) -> Self {
        let sign = Sign::of(&airport.point, airport.fuel == Some(true), None);
        let landing = Landing::at(airport, database);
        Self::of(&airport.point, sign, Some(landing))
    }

    fn of_the_crew(own: &UserPoint) -> Self {
        let point = NavPoint::new(own.ident, PointKind::User, own.at);
        Self::of(&point, Sign::of(&point, false, None), None)
    }

    /// Whether the two are the same waypoint.
    fn is(&self, other: &Self) -> bool {
        (self.ident, self.sign.kind, self.at) == (other.ident, other.sign.kind, other.at)
    }

    /// One whose distance nobody knows is behind all others.
    fn far(&self) -> f64 {
        self.way.distance_nm.unwrap_or(f64::INFINITY)
    }
}

/// Why a list has no waypoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nobody {
    /// There is none within reach.
    NoneNear,
    /// Nobody knows where the aircraft is.
    NoPosition,
    /// The database does not say. There may be one.
    Unreadable,
}

/// A list as a display shows it, with room for so many lines.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NearestList<const LINES: usize> {
    /// The waypoints that are in sight, or why there is none.
    pub lines: Result<[Option<Near>; LINES], Nobody>,
    /// How many are above the first line.
    pub above: usize,
    /// How many there are.
    pub all: usize,
    /// The one that is selected, counted from the first of all.
    pub selected: usize,
    /// The place of the aircraft is only reckoned.
    pub is_reckoned: bool,
    /// The database has more there that cannot be read.
    pub may_lack: bool,
}

/// What was asked last.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Asked {
    wanted: Wanted,
    at: LatLon,
    /// The database did not say all, so that there may be one more.
    may_hide: bool,
    /// When it could not be read at all.
    failed: Option<Time>,
}

/// The waypoints around the aircraft that a display remembers.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Nearest {
    /// The nearest first, and behind the last there is nothing.
    all: [Option<Near>; MOST],
    /// The one that the crew has selected. Until then it is always the nearest.
    chosen: Option<Near>,
    /// That one is no longer among the nearest, and is in the list all the same.
    is_kept: bool,
    asked: Option<Asked>,
    is_reckoned: bool,
    above: usize,
}

impl Nearest {
    /// Goes on with the aircraft there, for a display with room for so many `lines`. A list for others than
    /// the last begins anew. Without a place there is none, and none stays from the last place.
    pub(crate) fn follow(
        &mut self,
        wanted: Wanted,
        lines: usize,
        ground: Placed<Whereabouts>,
        points: &UserPoints,
        (database, now): (&dyn NavDb, Time),
    ) {
        if let Some(asked) = &self.asked
            && asked.wanted.kind() != wanted.kind()
        {
            *self = Self::default();
        }
        self.is_reckoned = ground.is_reckoned();
        let ground = ground.either();
        let Some(at) = ground.at else {
            self.all = [None; MOST];
            self.asked = None;
            return;
        };
        if self.is_to_ask(wanted, at, now) {
            self.ask(wanted, at, points, (database, now));
        }
        self.put_in_order(&ground);
        self.scroll(lines);
    }

    /// The waypoints of the crew are at hand, and it may have changed one.
    fn is_to_ask(&self, wanted: Wanted, at: LatLon, now: Time) -> bool {
        let is_long_ago = |failed| now.since(failed).is_none_or(|time| time >= AGAIN);
        self.asked.is_none_or(|asked| {
            wanted == Wanted::Points(PointKind::User)
                || asked.wanted != wanted
                || asked.at.distance_nm(at) >= AGAIN_NM
                || asked.failed.is_some_and(is_long_ago)
        })
    }

    fn ask(
        &mut self,
        wanted: Wanted,
        at: LatLon,
        points: &UserPoints,
        (database, now): (&dyn NavDb, Time),
    ) {
        self.all = [None; MOST];
        self.is_kept = false;
        let searched = self.fill(wanted, at, points, database);
        if searched.is_err() {
            // What it gave before it failed need not be the nearest.
            self.all = [None; MOST];
        }
        self.asked = Some(Asked {
            wanted,
            at,
            may_hide: searched.map_or(true, |found| found.left_out > 0),
            failed: searched.is_err().then_some(now),
        });
        if wanted == Wanted::Points(PointKind::User) {
            let is_there = |own: &UserPoint, chosen: &Near| own.at == chosen.at;
            self.chosen = self.chosen.filter(|chosen| {
                points
                    .get(chosen.ident)
                    .is_some_and(|own| is_there(own, chosen))
            });
        }
        if searched.is_ok()
            && let Some(chosen) = self.chosen
            && !self.waypoints().any(|near| near.is(&chosen))
        {
            let last = self.count().min(MOST.saturating_sub(1));
            if let Some(line) = self.all.get_mut(last) {
                *line = Some(chosen);
                self.is_kept = true;
            }
        }
    }

    /// Takes the nearest down, not yet with the way to them.
    fn fill(
        &mut self,
        wanted: Wanted,
        at: LatLon,
        points: &UserPoints,
        database: &dyn NavDb,
    ) -> Result<Found, NavDbError> {
        let mut lines = self.all.iter_mut();
        let mut put = |near: Near| {
            let Some(line) = lines.next() else {
                return ControlFlow::Break(());
            };
            *line = Some(near);
            ControlFlow::Continue(())
        };
        let kind = match wanted {
            Wanted::Airports(wanted) => {
                return database.nearest_airports(at, &wanted, MOST, &mut |airport| {
                    put(Near::airport(airport, database))
                });
            }
            Wanted::Points(PointKind::User) => {
                self.fill_with_own(at, points);
                return Ok(Found {
                    ended: Ended::All,
                    left_out: 0,
                    covered: true,
                });
            }
            Wanted::Points(kind) => kind,
        };
        database.nearest(kind, at, MOST, &mut |point| {
            if point.at.distance_nm(at) > NEAREST_NM {
                return ControlFlow::Break(());
            }
            let sends = match point.kind {
                PointKind::Vor | PointKind::Ndb => sent_by(point, database),
                _ => None,
            };
            put(Near::of(point, Sign::of(point, false, sends), None))
        })
    }

    /// The nearest of the crew, which are in the order of the alphabet.
    fn fill_with_own(&mut self, at: LatLon, points: &UserPoints) {
        for own in points.all() {
            let far = own.at.distance_nm(at);
            if far > NEAREST_NM {
                continue;
            }
            let before = |near: &Near| near.at.distance_nm(at) <= far;
            let place = self.waypoints().take_while(|near| before(near)).count();
            if let Some(behind @ [_, ..]) = self.all.get_mut(place..) {
                // The farthest of all falls out at the end.
                behind.rotate_right(1);
                if let Some(line) = behind.first_mut() {
                    *line = Some(Near::of_the_crew(own));
                }
            }
        }
    }

    /// Works out the way to each from where the aircraft is now, and puts the nearest first. One from which
    /// the aircraft has gone away too far is none of them any more, unless the crew has selected it.
    fn put_in_order(&mut self, ground: &Whereabouts) {
        let chosen = self.chosen;
        for line in &mut self.all {
            if let Some(near) = line {
                near.way = Ahead::straight(near.at, ground.here(), ground.east.valid());
                let is_chosen = chosen.is_some_and(|chosen| chosen.is(near));
                if near.far() > NEAREST_NM && !is_chosen {
                    *line = None;
                }
            }
        }
        self.all.sort_unstable_by(|one, other| {
            let far = |line: &Option<Near>| line.map_or(f64::INFINITY, |near| near.far());
            let ident = |line: &Option<Near>| line.map(|near| near.ident);
            let is_empty = |line: &Option<Near>| line.is_none();
            let by_distance = is_empty(one)
                .cmp(&is_empty(other))
                .then_with(|| far(one).total_cmp(&far(other)));
            by_distance.then_with(|| ident(one).cmp(&ident(other)))
        });
    }

    /// The selected one is always in sight, and the list does not move without need.
    fn scroll(&mut self, lines: usize) {
        let selected = self.selected();
        let lowest = selected.saturating_add(1).saturating_sub(lines);
        let last = self.count().saturating_sub(lines);
        self.above = self.above.min(last).clamp(lowest, selected);
    }

    fn waypoints(&self) -> impl Iterator<Item = &Near> {
        self.all.iter().map_while(Option::as_ref)
    }

    fn count(&self) -> usize {
        self.waypoints().count()
    }

    /// Which one is selected, counted from the first.
    fn selected(&self) -> usize {
        let place = |chosen: Near| self.waypoints().position(|near| near.is(&chosen));
        self.chosen.and_then(place).unwrap_or_default()
    }

    /// The one that is selected.
    pub(crate) fn chosen(&self) -> Option<&Near> {
        self.all.get(self.selected())?.as_ref()
    }

    /// Selects another one, so many places further on and not beyond the first and the last. False: it is the
    /// same as before.
    pub(crate) fn turn(&mut self, clicks: i8) -> bool {
        let before = self.selected();
        let last = self.count().saturating_sub(1);
        let to = before.saturating_add_signed(isize::from(clicks)).min(last);
        self.choose(to);
        to != before
    }

    /// Selects the one that is shown so now, which stays when another comes nearer.
    pub(crate) fn hold(&mut self) {
        self.choose(self.selected());
    }

    fn choose(&mut self, place: usize) {
        let Some(chosen) = self.all.get(place).copied().flatten() else {
            return;
        };
        let is_another = self.chosen.is_some_and(|before| !before.is(&chosen));
        if is_another && self.is_kept {
            // The one before has lost its place, and there may be a nearer one for it.
            self.asked = None;
        }
        self.chosen = Some(chosen);
    }

    /// What a display shows of it.
    pub(crate) fn list<const LINES: usize>(&self) -> NearestList<LINES> {
        let mut lines = [None; LINES];
        for (to, near) in lines.iter_mut().zip(self.waypoints().skip(self.above)) {
            *to = Some(*near);
        }
        let all = self.count();
        let nobody = match &self.asked {
            None => Nobody::NoPosition,
            Some(asked) if asked.may_hide => Nobody::Unreadable,
            Some(_) => Nobody::NoneNear,
        };
        NearestList {
            lines: if all > 0 { Ok(lines) } else { Err(nobody) },
            above: self.above,
            all,
            selected: self.selected(),
            is_reckoned: self.is_reckoned,
            may_lack: self.asked.is_some_and(|asked| asked.may_hide),
        }
    }
}

#[cfg(test)]
pub(crate) mod tests;
