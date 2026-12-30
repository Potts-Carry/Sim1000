// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the database and the crew have in the region of a map.
//!
//! To ask the database is dear, so each kind is asked for anew only when the map has another range or has moved by a
//! part of it, and in one step no more than one is.
//!
//! Not here yet: the taxiways of an airport.

mod questions;
mod ranked;
mod region;

use core::time::Duration;

use avionics_base::navdata::{AirwayLevel, NavDb, NavPoint, PointKind};

use self::questions::Asking;
use self::ranked::{Rank, Ranked};
use super::{Few, ShortName, Spot, SymbolKind, Symbols};
use crate::user_points::{UserPoint, UserPoints};
use crate::waypoint::{Sign, Waypoint};

pub(super) use self::questions::is_fault;
pub(crate) use self::region::View;
pub(super) use self::region::{apart, beside};

/// How many of a kind a map has room for: airports, stations and beacons, intersections and visual points, waypoints of
/// the crew, and legs of the airways of a level. Basis: assumed, requirement MAP-270.
const AIRPORTS: usize = 200;
const NAVAIDS: usize = 80;
const FIXES: usize = 300;
const OWN: usize = 60;
const LEGS: usize = 150;
/// A database that could not be read is asked again after this time, and the crew's own waypoints, which cost little,
/// are looked through again.
pub(super) const AGAIN: Duration = Duration::from_secs(10);
const OWN_AGAIN: Duration = Duration::from_secs(1);

/// A symbol with its name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mark {
    /// Where it stands.
    pub at: Spot,
    /// Its name.
    pub name: ShortName,
    /// What it is.
    pub sign: Sign,
}

impl From<&Waypoint> for Mark {
    fn from(waypoint: &Waypoint) -> Self {
        mark(&waypoint.point(), waypoint.sign())
    }
}

impl From<&UserPoint> for Mark {
    fn from(point: &UserPoint) -> Self {
        let point = NavPoint::new(point.ident, PointKind::User, point.at);
        mark(&point, Sign::of(&point, None))
    }
}

/// A leg of an airway.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Airway {
    /// The name of the airway.
    pub route: ShortName,
    /// It is one of the high ones.
    pub is_high: bool,
    /// The waypoints at its ends.
    pub ends: [Mark; 2],
}

/// For what a layer was asked.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Asked {
    view: View,
    /// Which of the kinds in it are wanted.
    wanted: [bool; 3],
}

/// The symbols of one or more kinds that are asked for together.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Layer<T, const N: usize> {
    its: Few<T, N>,
    asked: Option<Asked>,
    has_failed: bool,
}

impl<T: Copy, const N: usize> Layer<T, N> {
    const NONE: Self = Self {
        its: Few::NONE,
        asked: None,
        has_failed: false,
    };

    /// Leaves nothing in it.
    fn clear(&mut self) {
        self.its.clear();
        self.asked = None;
        self.has_failed = false;
    }

    /// Whether it has to be asked for anew. One of which nothing is wanted is empty.
    fn is_due(&mut self, wanted: [bool; 3], view: &View, again: Option<Duration>) -> bool {
        if wanted == [false; 3] {
            self.clear();
            return false;
        }
        self.asked.is_none_or(|asked| {
            let passed = view.now.since(asked.view.now);
            let is_old = again.is_some_and(|again| passed.is_none_or(|passed| passed >= again));
            is_old
                || asked.wanted != wanted
                || asked.view.range != view.range
                || !view.is_in(&asked.view)
        })
    }

    /// Fills it anew if it is due and `may_ask`. True: it did.
    fn follow(
        &mut self,
        wanted: [bool; 3],
        (view, may_ask): (&View, bool),
        ask: impl FnOnce(&mut Few<T, N>) -> bool,
    ) -> bool {
        let again = self.has_failed.then_some(AGAIN);
        let asks = self.is_due(wanted, view, again) && may_ask;
        if asks {
            self.fill(wanted, view, ask);
        }
        asks
    }

    /// Fills it anew with what `ask` finds, which tells whether the database failed.
    fn fill(&mut self, wanted: [bool; 3], view: &View, ask: impl FnOnce(&mut Few<T, N>) -> bool) {
        self.its.clear();
        self.asked = Some(Asked {
            view: *view,
            wanted,
        });
        self.has_failed = ask(&mut self.its);
        if self.has_failed {
            // Half of a region would look like all of it.
            self.its.clear();
        }
    }
}

/// The symbols of one map.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Marks {
    airports: Layer<Mark, AIRPORTS>,
    navaids: Layer<Mark, NAVAIDS>,
    fixes: Layer<Mark, FIXES>,
    own: Layer<Mark, OWN>,
    airways: [Layer<Airway, LEGS>; 2],
    /// Whether the stations have their compass roses.
    pub has_roses: bool,
}

impl Marks {
    /// None of them.
    pub(super) const NONE: Self = Self {
        airports: Layer::NONE,
        navaids: Layer::NONE,
        fixes: Layer::NONE,
        own: Layer::NONE,
        airways: [Layer::NONE; 2],
        has_roses: false,
    };

    /// These, as far as there is room for each kind.
    pub fn of(
        marks: impl IntoIterator<Item = Mark>,
        airways: impl IntoIterator<Item = Airway>,
    ) -> Self {
        let mut all = Self::NONE;
        for mark in marks {
            match mark.sign.kind {
                PointKind::Airport => all.airports.its.push(mark),
                PointKind::Vor | PointKind::Ndb => all.navaids.its.push(mark),
                PointKind::User => all.own.its.push(mark),
                _ => all.fixes.its.push(mark),
            }
        }
        let [low, high] = &mut all.airways;
        for airway in airways {
            let layer = if airway.is_high {
                &mut *high
            } else {
                &mut *low
            };
            layer.its.push(airway);
        }
        all
    }

    /// The legs of the airways.
    pub fn airways(&self) -> impl Iterator<Item = &Airway> {
        self.airways.iter().flat_map(|layer| layer.its.iter())
    }

    /// The symbols, those behind that matter less.
    pub fn iter(&self) -> impl Iterator<Item = &Mark> {
        let of_airports = self.airports.its.iter();
        let of_navaids = self.navaids.its.iter();
        of_airports
            .chain(of_navaids)
            .chain(self.own.its.iter())
            .chain(self.fixes.its.iter())
    }

    /// There are more in the region than have room.
    #[must_use]
    pub fn is_cut(&self) -> bool {
        self.airports.its.is_cut
            || self.navaids.its.is_cut
            || self.fixes.its.is_cut
            || self.own.its.is_cut
            || self.airways.iter().any(|layer| layer.its.is_cut)
    }

    /// The database could not be read.
    #[must_use]
    pub fn has_failed(&self) -> bool {
        self.airports.has_failed
            || self.navaids.has_failed
            || self.fixes.has_failed
            || self.airways.iter().any(|layer| layer.has_failed)
    }

    pub(super) fn clear(&mut self) {
        self.airports.clear();
        self.navaids.clear();
        self.fixes.clear();
        self.own.clear();
        self.airways.iter_mut().for_each(Layer::clear);
        self.has_roses = false;
    }

    /// Goes on to this `view`. At most one kind is asked for, and none unless it `may_ask`. True: one was. Without a
    /// place there are none.
    pub(crate) fn follow(
        &mut self,
        view: Option<View>,
        symbols: &Symbols,
        (database, points): (&dyn NavDb, &UserPoints),
        may_ask: bool,
    ) -> bool {
        let Some(view) = &view else {
            self.clear();
            return false;
        };
        let has = |kind| symbols.has(kind, view.range, view.detail);
        self.has_roses = symbols.compass_rose;
        self.look_at_own(view, has(SymbolKind::UserWaypoint), points);
        let airports = [
            has(SymbolKind::LargeAirport),
            has(SymbolKind::MediumAirport),
            has(SymbolKind::SmallAirport),
        ];
        let navaids = [has(SymbolKind::Station), has(SymbolKind::Beacon), false];
        let fixes = [
            has(SymbolKind::Intersection),
            has(SymbolKind::VisualPoint),
            false,
        ];
        let airways = [SymbolKind::LowAirway, SymbolKind::HighAirway];
        let airways = airways.map(|kind| [has(kind), false, false]);
        let its = Asking { view, database };
        let [low, high] = &mut self.airways;
        let turn = |has_asked: bool| (view, may_ask && !has_asked);

        let mut asked = false;
        asked |= self
            .airports
            .follow(airports, turn(asked), |to| its.airports(to, airports));
        asked |= self
            .navaids
            .follow(navaids, turn(asked), |to| its.navaids(to, navaids));
        asked |= self
            .fixes
            .follow(fixes, turn(asked), |to| its.fixes(to, fixes));
        for (layer, wanted, level) in [
            (low, airways[0], AirwayLevel::Low),
            (high, airways[1], AirwayLevel::High),
        ] {
            asked |= layer.follow(wanted, turn(asked), |to| its.airways(to, level));
        }
        asked
    }

    fn look_at_own(&mut self, view: &View, is_wanted: bool, points: &UserPoints) {
        let wanted = [is_wanted, false, false];
        if !self.own.is_due(wanted, view, Some(OWN_AGAIN)) {
            return;
        }
        self.own.fill(wanted, view, |its| {
            let mut ranked = Ranked::of(its);
            for point in points.all() {
                if let Some(far) = view.far(point.at) {
                    ranked.offer(Rank::of(far), || Some(point.into()));
                }
            }
            false
        });
    }
}

fn mark(point: &NavPoint, sign: Sign) -> Mark {
    Mark {
        at: Spot::of(point.at),
        name: ShortName::of(&point.ident),
        sign,
    }
}
