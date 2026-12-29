// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A waypoint that the crew looks for: one that it has made, or one of the database.
//!
//! A database that fails while it is asked has told nothing: what it gave before that need not be the first or
//! the nearest, and the crew must not take it for that.
//!
//! Not here yet: what the crew is told of a database whose time is over.

use core::cmp::Ordering;
use core::ops::ControlFlow;

use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_base::navdata::{
    NavDb, NavDbError, NavPoint, NavaidKind, PlaceName, PointKind, Region,
};

use crate::user_page::Entry;
use crate::user_points::{LETTERS, UserPoint, UserPoints};

mod confirmed;
mod navaid;
mod search;
mod sign;

pub(crate) use confirmed::Confirmed;
pub(crate) use navaid::sent_by;
pub use search::{Field, Search};
pub use sign::Sign;

/// So many of the waypoints with one identifier the window shows at a time. Basis: assumed, by the room in
/// 02177-03b#fig-5-24, where there are three and below them the height of one more.
pub const LINES: usize = 4;

/// A waypoint as a window shows it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Waypoint {
    /// Its identifier.
    pub ident: Ident,
    /// What it is.
    pub kind: PointKind,
    /// Where it is.
    pub at: LatLon,
    /// The name of the facility, or what the crew has written about a waypoint of its own.
    pub name: PlaceName,
    /// The city that an airport serves.
    pub city: PlaceName,
    /// The state or country in which it lies.
    pub region: Region,
    /// An airport with a control tower.
    pub is_towered: bool,
    /// An airport with services. Basis: assumed, for one that sells fuel.
    pub has_services: bool,
    /// What a navaid sends, where the database marks it.
    pub sends: Option<NavaidKind>,
    /// What the flight plan takes over beside that.
    figures: Figures,
}

/// What a point of the database has in figures.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Figures {
    elevation_ft: Option<f64>,
    khz: Option<u32>,
    longest_runway_ft: Option<f64>,
}

impl Waypoint {
    /// One of the crew.
    #[must_use]
    pub fn of_the_crew(point: &UserPoint) -> Self {
        Self {
            ident: point.ident,
            kind: PointKind::User,
            at: point.at,
            // A comment is shorter than a name can be.
            name: PlaceName::new(&point.comment).unwrap_or_default(),
            city: PlaceName::EMPTY,
            region: Region::EMPTY,
            is_towered: false,
            has_services: false,
            sends: None,
            figures: Figures::default(),
        }
    }

    /// One of the database, of which that tells the city too, and of an airport the services.
    #[must_use]
    pub fn of_the_database(point: &NavPoint, database: &dyn NavDb) -> Self {
        let (mut city, mut has_services) = (PlaceName::EMPTY, false);
        if point.kind == PointKind::Airport {
            // Without the airport in it there is nothing more to show.
            let _is_there = database.airport(&point.ident, &mut |airport| {
                city = PlaceName::new(airport.city).unwrap_or_default();
                has_services = airport.fuel == Some(true);
            });
        } else {
            let _is_known = database.station(point, &mut |station| {
                city = PlaceName::new(station.city).unwrap_or_default();
            });
        }
        Self {
            ident: point.ident,
            kind: point.kind,
            at: point.at,
            name: point.name,
            city,
            region: point.region,
            is_towered: point.towered,
            has_services,
            sends: if matches!(point.kind, PointKind::Vor | PointKind::Ndb) {
                sent_by(point, database)
            } else {
                None
            },
            figures: Figures {
                elevation_ft: point.elevation_ft.filter(|ft| ft.is_finite()),
                khz: point.khz,
                longest_runway_ft: point.longest_runway_ft.filter(|ft| ft.is_finite()),
            },
        }
    }

    /// How high it lies, in feet, where the database says so.
    #[must_use]
    pub const fn elevation_ft(&self) -> Option<f64> {
        self.figures.elevation_ft
    }

    /// The frequency of a navaid, kilohertz.
    #[must_use]
    pub const fn khz(&self) -> Option<u32> {
        self.figures.khz
    }

    /// The same as a flight plan takes it.
    pub(crate) fn point(&self) -> NavPoint {
        NavPoint {
            name: self.name,
            region: self.region,
            elevation_ft: self.figures.elevation_ft,
            khz: self.figures.khz,
            longest_runway_ft: self.figures.longest_runway_ft,
            towered: self.is_towered,
            ..NavPoint::new(self.ident, self.kind, self.at)
        }
    }
}

/// The waypoint that an entry has found.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Found {
    /// The nearest one with this identifier.
    pub waypoint: Waypoint,
    /// There are others that have the same one, of which the crew has not chosen yet.
    pub has_others: bool,
}

impl Found {
    /// The one that is meant, whoever else is called so.
    pub(crate) const fn alone(waypoint: Waypoint) -> Self {
        Self {
            waypoint,
            has_others: false,
        }
    }
}

/// Those that have one identifier, the nearest first.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Duplicates {
    /// Their identifier.
    pub ident: Ident,
    /// Where the aircraft was when the crew asked for them. Those nearest to it come first, and no other
    /// takes the place of the highlighted one because the aircraft moves on.
    pub near: LatLon,
    /// As many of them as the window shows.
    pub lines: [Option<Waypoint>; LINES],
    /// How many are above the first line.
    pub above: usize,
    /// How many there are.
    pub all: usize,
    /// The one that is highlighted, counted from the first of all.
    pub selected: usize,
}

impl Duplicates {
    /// The one that is highlighted.
    #[must_use]
    pub fn chosen(&self) -> Option<&Waypoint> {
        let line = self.selected.checked_sub(self.above)?;
        self.lines.get(line)?.as_ref()
    }
}

/// What is known of an identifier.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Asked {
    /// All that have it. While the database fails, that is one of the crew.
    all: Option<Duplicates>,
    /// The database may have more than it says, because it cannot be read there.
    may_have_more: bool,
    /// It said nothing at all.
    has_failed: bool,
}

/// Where a waypoint is looked for.
#[derive(Clone, Copy)]
pub(crate) struct Index<'a> {
    points: &'a UserPoints,
    database: &'a dyn NavDb,
    near: LatLon,
    /// Waypoints of this kind alone are looked for.
    only: Option<PointKind>,
}

impl<'a> Index<'a> {
    /// With the aircraft `here`. While that is not known the nearest are those next to where the equator
    /// crosses the first meridian, so that the order is always the same. Basis: assumed.
    pub(crate) fn new(
        points: &'a UserPoints,
        database: &'a dyn NavDb,
        here: Option<LatLon>,
    ) -> Self {
        let near = here.unwrap_or(LatLon::new(0.0, 0.0));
        Self {
            points,
            database,
            near,
            only: None,
        }
    }

    /// Whether the crew has deleted or changed this waypoint of its own since it was found.
    pub(crate) fn is_gone(&self, waypoint: &Waypoint) -> bool {
        let is_own = waypoint.kind == PointKind::User;
        let now = self.points.get(waypoint.ident).map(Waypoint::of_the_crew);
        is_own && now.as_ref() != Some(waypoint)
    }

    pub(crate) const fn database(&self) -> &'a dyn NavDb {
        self.database
    }

    /// The waypoint of the crew with this identifier, as it stands in a flight plan.
    pub(crate) fn own_point(&self, ident: Ident) -> Option<NavPoint> {
        self.points
            .get(ident)
            .map(|own| Waypoint::of_the_crew(own).point())
    }

    /// Whether the crew has a waypoint of its own with this identifier.
    pub(crate) fn has_own(&self, ident: Ident) -> bool {
        self.points.get(ident).is_some()
    }

    /// The same without the waypoints of another `kind`.
    pub(crate) fn of(self, kind: PointKind) -> Self {
        Self {
            only: Some(kind),
            ..self
        }
    }

    fn is_meant(&self, kind: PointKind) -> bool {
        is_waypoint(kind) && self.only.is_none_or(|only| only == kind)
    }

    /// The waypoint of the crew with this identifier, where those are looked for too.
    fn own(&self, ident: Ident) -> Option<&'a UserPoint> {
        self.points
            .get(ident)
            .filter(|_| self.is_meant(PointKind::User))
    }

    /// The first identifier that begins so, in the order of the alphabet with the figures before it, and the
    /// nearest waypoint that has it. Basis of the order: derived from 02177-03b#fig-5-23, where a nearer
    /// airport also begins with the letters up to the cursor. One that has more letters than can be entered
    /// is not found.
    pub(crate) fn beginning(&self, letters: &str) -> Option<Found> {
        if letters.is_empty() {
            return None;
        }
        let mut first: Option<(NavPoint, bool)> = None;
        let searched = self
            .database
            .starting_with(letters, self.near, usize::MAX, &mut |point| {
                if point.ident.len() <= LETTERS && self.is_meant(point.kind) {
                    let order = first
                        .as_ref()
                        .map(|(first, _)| point.ident.as_str().cmp(first.ident.as_str()));
                    match order {
                        None | Some(Ordering::Less) => first = Some((point.clone(), false)),
                        Some(Ordering::Equal) => {
                            if let Some((_, has_others)) = &mut first {
                                *has_others = true;
                            }
                        }
                        Some(Ordering::Greater) => {}
                    }
                }
                ControlFlow::Continue(())
            });
        let first = first.filter(|_| searched.is_ok());
        let of_the_crew = self.points.beginning(letters);
        let of_the_crew = of_the_crew.filter(|_| self.is_meant(PointKind::User));
        let of_the_crew = of_the_crew.map(Waypoint::of_the_crew);
        let Some((point, has_others)) = first else {
            return of_the_crew.map(|waypoint| Found {
                waypoint,
                has_others: false,
            });
        };
        let of_the_database = || Waypoint::of_the_database(&point, self.database);
        let Some(own) = of_the_crew else {
            return Some(Found {
                waypoint: of_the_database(),
                has_others,
            });
        };
        let order = own.ident.as_str().cmp(point.ident.as_str());
        let is_nearer = own.at.distance_nm(self.near) <= point.at.distance_nm(self.near);
        Some(match order {
            Ordering::Less => Found {
                waypoint: own,
                has_others: false,
            },
            Ordering::Greater => Found {
                waypoint: of_the_database(),
                has_others,
            },
            Ordering::Equal => Found {
                waypoint: if is_nearer { own } else { of_the_database() },
                has_others: true,
            },
        })
    }

    /// The nearest one that is called just so.
    pub(crate) fn exactly(&self, ident: Ident) -> Option<Found> {
        let all = self.duplicates(ident, 0, 0)?;
        Some(Found {
            waypoint: *all.chosen()?,
            has_others: all.all > 1,
        })
    }

    /// What an entry has found, whose letters behind the cursor it fills in. With no letter at the cursor the
    /// identifier has ended there.
    pub(crate) fn follow(&self, entry: &mut Entry) -> Option<Found> {
        let begun = entry.begun();
        let found = if entry.has_ended() {
            self.exactly(begun)
        } else {
            self.beginning(&begun)
        };
        entry.complete(found.map(|found| found.waypoint.ident));
        found
    }

    /// All that are called `ident`, of which the one at the place `selected` is highlighted, or the last one
    /// where there are fewer. None: there is none.
    pub(crate) fn duplicates(
        &self,
        ident: Ident,
        selected: usize,
        above: usize,
    ) -> Option<Duplicates> {
        self.asked(ident, selected, above).all
    }

    /// The same ones as they are now, with the highlight so many places further on. None: there is none left, or
    /// the database cannot be read now and does not say.
    pub(crate) fn turned(&self, all: &Duplicates, clicks: i8) -> Option<Duplicates> {
        let selected = all.selected.saturating_add_signed(isize::from(clicks));
        let asked = self.as_from(all.near).asked(all.ident, selected, all.above);
        asked.all.filter(|_| !asked.has_failed)
    }

    /// The same with the aircraft there.
    const fn as_from(&self, near: LatLon) -> Self {
        Self { near, ..*self }
    }

    /// What is known of those that are called `ident`.
    fn asked(&self, ident: Ident, selected: usize, above: usize) -> Asked {
        let asked = self.asked_once(ident, selected, above);
        match &asked.all {
            // There are fewer than before, and the last of them is another than those that were taken down.
            Some(all) if all.selected >= all.all => {
                self.asked_once(ident, all.all.saturating_sub(1), above)
            }
            _ => asked,
        }
    }

    /// The same in one question, so that how many there are and which they are always goes together.
    fn asked_once(&self, ident: Ident, selected: usize, above: usize) -> Asked {
        if ident.is_empty() {
            return Asked::default();
        }
        // The window follows the cursor and does not move without need.
        let lowest = selected.saturating_sub(LINES.saturating_sub(1));
        let above = above.clamp(lowest, selected);
        let mut found = Duplicates {
            ident,
            near: self.near,
            lines: [None; LINES],
            above,
            all: 0,
            selected,
        };
        let put = |place: usize, waypoint: &dyn Fn() -> Waypoint| {
            let line = place.checked_sub(above);
            if let Some(line) = line.and_then(|line| found.lines.get_mut(line)) {
                *line = Some(waypoint());
            }
            found.all = found.all.saturating_add(1);
        };
        let searched = self.each_named(ident, put);
        if searched.is_err() {
            let own = self.own(ident).map(Waypoint::of_the_crew);
            let mut lines = [None; LINES];
            let [first, ..] = &mut lines;
            *first = own;
            found = Duplicates {
                lines,
                above: 0,
                all: usize::from(own.is_some()),
                selected: 0,
                ..found
            };
        }
        let has_failed = searched.is_err_and(may_hide);
        Asked {
            may_have_more: has_failed || searched == Ok(true),
            has_failed,
            all: (found.all > 0).then_some(found),
        }
    }

    /// Goes through all that are called `ident`, the nearest first, each with its place. True: the database has
    /// entries that it could not read, and one of them may be called so too.
    fn each_named(
        &self,
        ident: Ident,
        mut each: impl FnMut(usize, &dyn Fn() -> Waypoint),
    ) -> Result<bool, NavDbError> {
        let own = self.own(ident);
        let far = |at: LatLon| at.distance_nm(self.near);
        let mut own = own.map(|point| (far(point.at), point));
        let mut place = 0_usize;
        let searched = self
            .database
            .named(&ident, self.near, usize::MAX, &mut |point| {
                if !self.is_meant(point.kind) {
                    return ControlFlow::Continue(());
                }
                if let Some((_, own)) = own.take_if(|(own, _)| *own <= far(point.at)) {
                    each(place, &|| Waypoint::of_the_crew(own));
                    place = place.saturating_add(1);
                }
                each(place, &|| Waypoint::of_the_database(point, self.database));
                place = place.saturating_add(1);
                ControlFlow::Continue(())
            });
        if let Some((_, own)) = own {
            each(place, &|| Waypoint::of_the_crew(own));
        }
        searched.map(|search| search.left_out > 0)
    }
}

/// Whether a database that answers so may have what was looked for.
pub(crate) const fn may_hide(why: NavDbError) -> bool {
    match why {
        NavDbError::Missing | NavDbError::NotCovered => false,
        NavDbError::Unreadable | NavDbError::TooLong | NavDbError::OtherEdition => true,
    }
}

/// Whether a flight plan can lead over a point of this kind.
const fn is_waypoint(kind: PointKind) -> bool {
    match kind {
        PointKind::Airport
        | PointKind::Vor
        | PointKind::Ndb
        | PointKind::Fix
        | PointKind::VisualPoint
        | PointKind::User => true,
        PointKind::Runway | PointKind::City | PointKind::Centre | PointKind::FlightService => false,
    }
}

#[cfg(test)]
pub(crate) mod tests;
