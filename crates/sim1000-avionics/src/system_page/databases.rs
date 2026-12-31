// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the box with the databases says, line by line.

use core::ops::ControlFlow;

use avionics_base::memory::Name;
use avionics_base::navdata::{Edition, Holds, NavDb};
use avionics_base::readings::{Readings, UnitKind};
use avionics_base::time::Time;

use super::DATABASE_LINES;
use crate::unit::told;

/// There is one for each kind of data, and of so many kinds the core knows.
const MOST: usize = 7;
/// The lines of each: its name, and what is said of it.
const LINES_OF_ONE: usize = 5;

/// A line of the box.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DatabaseLine {
    /// The name of a database, which begins what is said of it.
    Head(&'static str),
    /// Something that is said of it.
    Says(&'static str, Shown),
}

/// A value of a database.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Shown {
    /// Its words. None: nobody tells it.
    pub words: Option<Name<24>>,
    /// The day is not one on which the database is good, for the aircraft is before its first or after its last.
    pub is_out: bool,
}

/// What is said of one database.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Told {
    holds: Holds,
    pub(crate) region: Shown,
    pub(crate) number: Shown,
    pub(crate) effective: Shown,
    pub(crate) expires: Shown,
    effective_utc_s: Option<i64>,
    expires_utc_s: Option<i64>,
}

/// The databases of a display.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Databases([Option<Told>; MOST]);

impl Databases {
    /// Those of this `database`. With one that tells nothing of itself that for the navigation is
    /// not available.
    pub(crate) fn of(database: &dyn NavDb, readings: &Readings<'_>, now: Time) -> Self {
        let mut all = [None; MOST];
        let utc = told(readings.utc, UnitKind::SatelliteReceiver, 1, now).unix_s();
        let mut take = |edition: &Edition<'_>| {
            let candidate = Told::of(edition, utc);
            insert_or_merge(&mut all, candidate);
            ControlFlow::Continue(())
        };
        // One that fails on the way says nothing, as one that is not there: what it has said may be wrong too.
        if database.editions(&mut take).is_err() {
            all = [None; MOST];
        }
        if let [first @ None, ..] = &mut all {
            *first = Some(Told::NOT_AVAILABLE);
        }
        Self(all)
    }

    /// What is said of the one that holds this.
    pub(crate) fn of_kind(&self, holds: Holds) -> Option<&Told> {
        self.0.iter().flatten().find(|told| told.holds == holds)
    }

    /// How many lines there are.
    pub(super) fn lines(&self) -> usize {
        let there = self.0.iter().flatten().count();
        there.saturating_mul(LINES_OF_ONE)
    }

    /// The lines in sight below so many others.
    pub(super) fn in_sight(&self, above: usize) -> [Option<DatabaseLine>; DATABASE_LINES] {
        let mut lines = [None; DATABASE_LINES];
        let all = self.0.iter().flatten().flat_map(Told::lines);
        for (line, one) in lines.iter_mut().zip(all.skip(above)) {
            *line = Some(one);
        }
        lines
    }
}

impl Told {
    pub(crate) const NOT_AVAILABLE: Self = Self {
        holds: Holds::Navigation,
        region: Shown {
            words: None,
            is_out: false,
        },
        number: Shown {
            words: None,
            is_out: false,
        },
        effective: Shown {
            words: None,
            is_out: false,
        },
        expires: Shown {
            words: None,
            is_out: false,
        },
        effective_utc_s: None,
        expires_utc_s: None,
    };

    /// What this edition says at so many seconds of universal time. While nobody knows the day, no database is out
    /// of its time.
    fn of(edition: &Edition<'_>, utc_s: Option<f64>) -> Self {
        let is_early = |begins: i64| utc_s.is_some_and(|now| now < begins as f64);
        Self {
            holds: edition.holds,
            region: Shown::of(edition.coverage, false),
            // bounded: that is a field, whose word is that of its number.
            number: Shown::of(edition.cycle, false),
            effective: Shown::of(
                edition.effective,
                edition.effective_utc_s.is_some_and(is_early),
            ),
            expires: Shown::of(
                edition.expires,
                utc_s.is_some_and(|now| edition.expired(now)),
            ),
            effective_utc_s: edition.effective_utc_s,
            expires_utc_s: edition.expires_utc_s,
        }
    }

    /// Combines another sub-pack of the same [`Holds`] kind, keeping the strictest validity window
    /// (latest effective date, earliest expiry date, and out-of-date if any sub-pack is out).
    fn merge(&mut self, other: Self) {
        if self.region.words.is_none() {
            self.region = other.region;
        }
        if self.number.words.is_none() {
            self.number = other.number;
        }
        let take_other_eff = match (self.effective_utc_s, other.effective_utc_s) {
            (None, Some(_)) => true,
            (Some(a), Some(b)) => b > a,
            (None, None) => !self.effective.is_out && other.effective.is_out,
            (Some(_), None) => false,
        };
        if take_other_eff {
            self.effective.words = other.effective.words;
            self.effective_utc_s = other.effective_utc_s;
        }
        self.effective.is_out |= other.effective.is_out;

        let take_other_exp = match (self.expires_utc_s, other.expires_utc_s) {
            (None, Some(_)) => true,
            (Some(a), Some(b)) => b < a,
            (None, None) => !self.expires.is_out && other.expires.is_out,
            (Some(_), None) => false,
        };
        if take_other_exp {
            self.expires.words = other.expires.words;
            self.expires_utc_s = other.expires_utc_s;
        }
        self.expires.is_out |= other.expires.is_out;
    }

    fn lines(&self) -> [DatabaseLine; LINES_OF_ONE] {
        [
            DatabaseLine::Head(head(self.holds)),
            DatabaseLine::Says("Region", self.region),
            DatabaseLine::Says("Cycle", self.number),
            DatabaseLine::Says("Effective", self.effective),
            DatabaseLine::Says("Expires", self.expires),
        ]
    }
}

impl Shown {
    /// These words, unless there are none or more than there is room for.
    fn of(words: &str, is_out: bool) -> Self {
        let words = Name::new(words).ok().filter(|words| !words.is_empty());
        Self { words, is_out }
    }
}

/// Inserts `candidate` into the first empty slot, or merges it into the existing entry with the
/// same [`Holds`] kind.
fn insert_or_merge(all: &mut [Option<Told>; MOST], candidate: Told) {
    for slot in all.iter_mut() {
        match slot {
            Some(existing) if existing.holds == candidate.holds => {
                existing.merge(candidate);
                return;
            }
            None => {
                *slot = Some(candidate);
                return;
            }
            Some(_) => {}
        }
    }
}

/// The name of a database. Basis: that of the navigation is in 02177-03b#fig-1-7, and the others are assumed after it.
const fn head(holds: Holds) -> &'static str {
    match holds {
        Holds::Navigation => "Navigation - INTERNAL",
        Holds::TerminalCharts => "Terminal Charts - INTERNAL",
        Holds::Taxiways => "Taxiways - INTERNAL",
        Holds::Obstacles => "Obstacle - INTERNAL",
        Holds::Terrain => "Terrain - INTERNAL",
        Holds::Directory => "Airport Directory - INTERNAL",
        Holds::Charts => "IFR/VFR Charts - INTERNAL",
    }
}
