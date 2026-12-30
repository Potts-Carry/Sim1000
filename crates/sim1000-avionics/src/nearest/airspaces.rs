// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The airspaces of which the crew is told: those in which the aircraft is, those that its track enters soon and
//! those close by. 02177-03b#s5-4-nearest-airspace.
//!
//! The crew chooses for which of them there are messages. The list on the page has them all.

use core::ops::ControlFlow;
use core::time::Duration;

use avionics_base::earth::LatLon;
use avionics_base::memory::Name;
use avionics_base::navdata::{
    Airspace, AirspaceClass, AirspaceId, Found, Limit, NavDb, NavDbError, PublishedLimit,
};
use avionics_base::time::Time;

use crate::dead_reckoning::Placed;
use crate::flight_plan::reckoned::Whereabouts;
use crate::nearest::Nobody;
use crate::setup::{AirspaceAlerts, AirspaceKind};
use crate::waypoint::may_hide;
use crate::waypoint_page::as_much_of;

/// So many airspaces are told of at a time. Basis: assumed; more of them than this meet nowhere on a chart.
pub const MOST: usize = 24;
/// The database is asked as often as this. Basis: assumed.
const AGAIN: Duration = Duration::from_secs(1);
/// What is no farther away than this is close by, nautical miles: 02177-03b#tab-5-9.
const NEAR_NM: f64 = 2.0;
/// What the track enters within this time is ahead, seconds: 02177-03b#tab-5-9.
const AHEAD_S: f64 = 600.0;
const HOUR_S: f64 = 3_600.0;
/// A flight level counts so many feet.
const LEVEL_FT: f64 = 100.0;

/// How an airspace lies to the aircraft, in the order of the list. Basis of the order: assumed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Proximity {
    /// The aircraft is in it.
    Inside,
    /// Its track enters it soon, and it is close by.
    AheadNear,
    /// Its track enters it soon.
    Ahead,
    /// It is close by, and the track does not enter it.
    Near,
}

impl Proximity {
    const ALL: [Self; 4] = [Self::Inside, Self::AheadNear, Self::Ahead, Self::Near];
}

/// An airspace of which the crew is told.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NearAirspace {
    /// Which one it is.
    pub id: AirspaceId,
    /// Its name, as much of it as there is room for.
    pub name: Name<48>,
    /// The identifier under which it is published, as that of the airport for which it is there.
    pub ident: Option<Name<12>>,
    /// Its class.
    pub class: AirspaceClass,
    /// Who controls it, if the database tells.
    pub agency: Option<Name<48>>,
    /// Where it begins and where it ends.
    pub floor: Limit,
    /// The upper one.
    pub ceiling: Limit,
    /// How it lies to the aircraft.
    pub proximity: Proximity,
    /// After what time the aircraft enters it, where that lies ahead.
    pub entry: Option<Duration>,
    /// Whether the crew wants messages for its kind.
    pub has_message: bool,
    /// How far it is to its nearest edge, nautical miles.
    pub edge_nm: f64,
}

impl NearAirspace {
    /// Whether the two are the same airspace in the same place, with a message for both.
    fn is_told_as(&self, other: &Self) -> bool {
        (self.id, self.proximity) == (other.id, other.proximity)
            && self.has_message
            && other.has_message
    }

    /// The order of the list: the way to the entry counts before that to the edge.
    fn before(&self, other: &Self) -> core::cmp::Ordering {
        let by_time = |one: &Self| one.entry.map_or(f64::INFINITY, |entry| entry.as_secs_f64());
        let by_place = self.proximity.cmp(&other.proximity);
        by_place
            .then(by_time(self).total_cmp(&by_time(other)))
            .then(self.edge_nm.total_cmp(&other.edge_nm))
            .then(self.id.number.cmp(&other.id.number))
    }
}

/// For which of the four places there is an airspace with a message, and for which there is another one than before.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct AirspaceNews {
    holds: [bool; 4],
    comes: [bool; 4],
}

impl AirspaceNews {
    /// Whether an airspace lies so.
    pub(crate) fn holds(&self, proximity: Proximity) -> bool {
        of(proximity, &self.holds)
    }

    /// Whether another one has just come there.
    pub(crate) fn comes(&self, proximity: Proximity) -> bool {
        of(proximity, &self.comes)
    }
}

fn of(proximity: Proximity, each: &[bool; 4]) -> bool {
    let mut all = Proximity::ALL.into_iter().zip(each);
    all.any(|(its, is_so)| its == proximity && *is_so)
}

/// How high the aircraft and the ground beneath it are, in feet, as far as anybody knows.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Heights {
    /// The altitude that the altimeter shows.
    pub(crate) above_sea: Option<f64>,
    /// The altitude with standard pressure, by which flight levels count.
    pub(crate) pressure: Option<f64>,
}

/// The airspaces that the deck remembers for both displays.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Airspaces {
    all: [Option<NearAirspace>; MOST],
    asked: Option<Asked>,
    comes: [bool; 4],
    is_reckoned: bool,
}

impl Default for Airspaces {
    fn default() -> Self {
        Self::NONE
    }
}

/// What was asked last, and what came of it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Asked {
    at: Time,
    alerts: AirspaceAlerts,
    /// The database could not read all that it has, or there are more than this has room for.
    may_lack: bool,
    /// It has none, or does not vouch for having all that is there.
    is_partial: bool,
}

impl Airspaces {
    /// Without any airspace. As a constant it is written where it is to lie.
    pub(crate) const NONE: Self = Self {
        all: [None; MOST],
        asked: None,
        comes: [false; 4],
        is_reckoned: false,
    };

    /// Goes on with the aircraft there and as high as that. Without a place there is no airspace.
    pub(crate) fn follow(
        &mut self,
        ground: Placed<Whereabouts>,
        heights: Heights,
        alerts: AirspaceAlerts,
        (database, now): (&dyn NavDb, Time),
    ) {
        self.comes = [false; 4];
        self.is_reckoned = ground.is_reckoned();
        let ground = ground.either();
        let Some(at) = ground.at else {
            self.all = [None; MOST];
            self.asked = None;
            return;
        };
        let is_answered = self.asked.is_some_and(|asked| {
            asked.alerts == alerts && now.since(asked.at).is_some_and(|time| time < AGAIN)
        });
        if is_answered {
            return;
        }
        let before = core::mem::replace(&mut self.all, [None; MOST]);
        let aircraft = Aircraft {
            at,
            track_deg: ground.track.valid().map(|track| track.0),
            speed_kt: ground.ground_speed.valid().map(|speed| speed.0),
            heights,
            ground_ft: database.terrain_ft(at).ok().flatten(),
        };
        let (searched, may_lack) = self.ask(&aircraft, alerts, database);
        if searched.is_err() {
            // What it gave before it failed need not be all that is here.
            self.all = [None; MOST];
        }
        self.asked = Some(Asked {
            at: now,
            alerts,
            may_lack: may_lack || searched.map_or_else(may_hide, |found| found.left_out > 0),
            is_partial: searched.map_or(true, |found| !found.covered),
        });
        self.all.sort_unstable_by(|one, other| match (one, other) {
            (Some(one), Some(other)) => one.before(other),
            _ => one.is_none().cmp(&other.is_none()),
        });
        for (comes, proximity) in self.comes.iter_mut().zip(Proximity::ALL) {
            let mut now = self.all.iter().flatten();
            *comes = now.any(|one| {
                let mut before = before.iter().flatten();
                one.proximity == proximity
                    && one.has_message
                    && !before.any(|other| other.is_told_as(one))
            });
        }
    }

    /// Takes down those of which the crew is told. Whether some of that is missing: there are more than there is room for,
    /// or the database did not say of one whether it lies ahead.
    fn ask(
        &mut self,
        aircraft: &Aircraft,
        alerts: AirspaceAlerts,
        database: &dyn NavDb,
    ) -> (Result<Found, NavDbError>, bool) {
        let mut lines = self.all.iter_mut();
        let mut may_lack = false;
        let reach_nm = aircraft.reach_nm().max(NEAR_NM);
        let searched = database.airspaces(aircraft.at, reach_nm, usize::MAX, &mut |airspace| {
            let Some((near, is_sure)) = aircraft.is_told_of(airspace, alerts, database) else {
                return ControlFlow::Continue(());
            };
            may_lack |= !is_sure;
            let Some(near) = near else {
                return ControlFlow::Continue(());
            };
            let Some(line) = lines.next() else {
                may_lack = true;
                return ControlFlow::Break(());
            };
            *line = Some(near);
            ControlFlow::Continue(())
        });
        (searched, may_lack)
    }

    /// What there is for the messages.
    pub(crate) fn news(&self) -> AirspaceNews {
        let holds = Proximity::ALL.map(|proximity| {
            let mut all = self.all.iter().flatten();
            all.any(|one| one.proximity == proximity && one.has_message)
        });
        AirspaceNews {
            holds,
            comes: self.comes,
        }
    }

    /// All of them, in the order of the list.
    pub(crate) fn all(&self) -> impl Iterator<Item = &NearAirspace> {
        self.all.iter().map_while(Option::as_ref)
    }

    /// Why there is none, where there is none.
    pub(crate) fn nobody(&self) -> Nobody {
        match &self.asked {
            None => Nobody::NoPosition,
            Some(asked) if asked.may_lack => Nobody::Unreadable,
            Some(asked) if asked.is_partial => Nobody::NoneListed,
            Some(_) => Nobody::NoneNear,
        }
    }

    /// Whether there may be more of them.
    pub(crate) fn may_lack(&self) -> bool {
        self.asked.is_some_and(|asked| asked.may_lack)
    }

    /// Whether the place of the aircraft is only reckoned.
    pub(crate) const fn is_reckoned(&self) -> bool {
        self.is_reckoned
    }
}

/// Where the aircraft is and where it goes.
struct Aircraft {
    at: LatLon,
    track_deg: Option<f64>,
    speed_kt: Option<f64>,
    heights: Heights,
    /// How high the ground beneath it is.
    ground_ft: Option<f64>,
}

impl Aircraft {
    /// How far it goes until what lies there is no longer ahead.
    fn reach_nm(&self) -> f64 {
        self.speed_kt.unwrap_or_default() * AHEAD_S / HOUR_S
    }

    /// How high it is above this limit, feet. None: nobody can tell.
    fn above_ft(&self, limit: &Limit) -> Option<f64> {
        let is_at = match limit.published {
            PublishedLimit::AboveSea(feet) => Some(feet),
            PublishedLimit::AboveGround(feet) => {
                let here = self.ground_ft.map(|ground| ground + feet);
                here.or(limit.above_sea_ft)
            }
            PublishedLimit::FlightLevel(level) => {
                return Some(self.heights.pressure? - f64::from(level) * LEVEL_FT);
            }
            PublishedLimit::Surface | PublishedLimit::Unlimited | PublishedLimit::Untold => None,
        };
        Some(self.heights.above_sea? - is_at?)
    }

    /// Whether it is as high as this airspace, which counts as higher and lower by the buffer. A limit of which nobody
    /// can tell where the aircraft is keeps no message back. Basis: assumed, ASP-026.
    fn is_as_high(&self, airspace: &Airspace<'_>, buffer_ft: f64) -> bool {
        let is_above = self
            .above_ft(&airspace.floor)
            .is_none_or(|above| above >= -buffer_ft);
        let is_below = self
            .above_ft(&airspace.ceiling)
            .is_none_or(|above| above <= buffer_ft);
        is_above && is_below
    }

    /// The airspace as the crew is told of it, if it is, and whether that is sure. None: it is not as high as that, or
    /// of a class of which nobody is told.
    fn is_told_of(
        &self,
        airspace: &Airspace<'_>,
        alerts: AirspaceAlerts,
        database: &dyn NavDb,
    ) -> Option<(Option<NearAirspace>, bool)> {
        let kind = AirspaceKind::of(airspace.class)?;
        if !self.is_as_high(airspace, alerts.buffer_ft.into()) {
            return None;
        }
        let edge_nm = airspace.beside.edge_nm;
        let is_near = edge_nm <= NEAR_NM;
        let is_inside = airspace.beside.is_inside;
        let way = self.track_deg.zip(self.speed_kt).filter(|_| !is_inside);
        let ahead = way.map_or(Ok(None), |(track, _)| {
            database.airspace_ahead_nm(airspace.id, self.at, track, self.reach_nm())
        });
        let far_nm = ahead.ok().flatten();
        let entry = far_nm.zip(way).and_then(|(far_nm, (_, speed))| {
            Duration::try_from_secs_f64(libm::round(far_nm * HOUR_S / speed)).ok()
        });
        let proximity = match entry {
            _ if is_inside => Proximity::Inside,
            Some(_) if is_near => Proximity::AheadNear,
            Some(_) => Proximity::Ahead,
            None if is_near => Proximity::Near,
            None => return Some((None, ahead.is_ok())),
        };
        let near = NearAirspace {
            id: airspace.id,
            name: as_much_of(airspace.name),
            ident: airspace.ident.map(as_much_of),
            class: airspace.class,
            agency: airspace.agency.map(as_much_of),
            floor: airspace.floor,
            ceiling: airspace.ceiling,
            proximity,
            entry,
            has_message: alerts.is_on(kind),
            edge_nm,
        };
        Some((Some(near), ahead.is_ok()))
    }
}

#[cfg(test)]
pub(crate) mod tests;
