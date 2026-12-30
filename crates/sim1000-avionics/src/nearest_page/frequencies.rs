// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The `NRST - Nearest Frequencies` page: nearby ARTCC, FSS, and airport weather frequencies.
//!
//! Window selection follows 02177-03b#fig-4-12 (`Select ARTCC Window`, `Select FSS Window`,
//! `Select WX Window`) and auto-tuning follows 02177-03b#s4-2-auto-tuning-the-com-frequency.

use core::ops::ControlFlow;
use core::time::Duration;

use avionics_base::earth::LatLon;
use avionics_base::memory::{Ident, Name};
use avionics_base::navdata::{Found, NEAREST_NM, NavDb, NavDbError, NavPoint, PointKind};
use avionics_base::time::Time;

use crate::dead_reckoning::Placed;
use crate::flight_plan::reckoned::Whereabouts;
use crate::navigation_status::Ahead;
use crate::nearest::Nobody;

/// How many frequencies are visible at once in each window. Basis: assumed.
pub const FREQ_SHOWN: usize = 4;
/// How many frequencies are retained per section, nearest first. Basis: assumed.
pub const FREQ_MOST: usize = 12;
/// Re-query the database after moving this far, nautical miles. Basis: assumed.
const AGAIN_NM: f64 = 1.0;
/// Retry delay after an unreadable database error. Basis: assumed.
const AGAIN: Duration = Duration::from_secs(1);

/// Which of the three windows on the Nearest Frequencies page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FreqSection {
    /// En route control centre frequencies.
    Artcc,
    /// Flight service station frequencies.
    Fss,
    /// Automated airport weather frequencies (ASOS, ATIS, AWOS).
    Wx,
}

impl FreqSection {
    /// All three sections, from top to bottom.
    pub const ALL: [Self; 3] = [Self::Artcc, Self::Fss, Self::Wx];

    /// The box heading and softkey label.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Artcc => "ARTCC",
            Self::Fss => "FSS",
            Self::Wx => "WX",
        }
    }
}

/// What service a listed frequency provides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FreqService {
    /// En route control centre.
    Artcc,
    /// Flight service station.
    Fss,
    /// Automated surface observing system.
    Asos,
    /// Automatic terminal information service.
    Atis,
    /// Automated weather observing system.
    Awos,
}

impl FreqService {
    /// Short display label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Artcc => "ARTCC",
            Self::Fss => "FSS",
            Self::Asos => "ASOS",
            Self::Atis => "ATIS",
            Self::Awos => "AWOS",
        }
    }

    /// Classifies an airport communication frequency if it broadcasts weather.
    fn from_airport(service: &str) -> Option<Self> {
        let trimmed = service.trim();
        if trimmed.eq_ignore_ascii_case("ASOS") {
            Some(Self::Asos)
        } else if trimmed.eq_ignore_ascii_case("ATIS") {
            Some(Self::Atis)
        } else if trimmed.eq_ignore_ascii_case("AWOS") {
            Some(Self::Awos)
        } else {
            None
        }
    }
}

/// One frequency entry in an ARTCC, FSS, or WX window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrequencyEntry {
    /// Identifier of the radio site (ARTCC/FSS) or airport (WX).
    pub ident: Ident,
    /// Facility or airport name.
    pub name: Name<24>,
    /// Service kind.
    pub service: FreqService,
    /// Frequency in kilohertz.
    pub khz: u32,
    /// Site location.
    pub at: LatLon,
    /// Bearing and distance from the aircraft.
    pub way: Ahead,
}

impl FrequencyEntry {
    fn far(&self) -> f64 {
        self.way.distance_nm.unwrap_or(f64::INFINITY)
    }

    fn key(&self) -> EntryKey {
        EntryKey {
            ident: self.ident,
            service: self.service,
            khz: self.khz,
            at: self.at,
        }
    }
}

/// Identifies a listed frequency across re-sorts while the cursor holds it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct EntryKey {
    ident: Ident,
    service: FreqService,
    khz: u32,
    at: LatLon,
}

/// What one window on the Nearest Frequencies page shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrequencySection {
    /// The visible entries, or why none are shown.
    pub lines: Result<[Option<FrequencyEntry>; FREQ_SHOWN], Nobody>,
    /// How many entries sit above the first visible row.
    pub above: usize,
    /// Total entries in this section.
    pub all: usize,
    /// Whether aircraft position is dead-reckoned.
    pub is_reckoned: bool,
    /// Whether unreadable database entries may be missing.
    pub may_lack: bool,
}

/// What the Nearest Frequencies page shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NearestFrequencies {
    /// En route control centre frequencies.
    pub artcc: FrequencySection,
    /// Flight service station frequencies.
    pub fss: FrequencySection,
    /// Airport weather frequencies.
    pub wx: FrequencySection,
}

impl NearestFrequencies {
    /// Returns the window for `which`.
    #[must_use]
    pub const fn section(&self, which: FreqSection) -> &FrequencySection {
        match which {
            FreqSection::Artcc => &self.artcc,
            FreqSection::Fss => &self.fss,
            FreqSection::Wx => &self.wx,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Asked {
    at: LatLon,
    may_hide: bool,
    is_partial: bool,
    failed: Option<Time>,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct SectionCache {
    all: [Option<FrequencyEntry>; FREQ_MOST],
    asked: Option<Asked>,
    above: usize,
    is_reckoned: bool,
}

/// Cached state for all three windows of the Nearest Frequencies page.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct FrequenciesState {
    artcc: SectionCache,
    fss: SectionCache,
    wx: SectionCache,
    /// The entry held by the active cursor so re-sorting never jumps to another station.
    held: Option<(FreqSection, EntryKey)>,
}

impl FrequenciesState {
    pub(super) fn follow(
        &mut self,
        ground: Placed<Whereabouts>,
        (database, now): (&dyn NavDb, Time),
    ) {
        self.artcc
            .follow(FreqSection::Artcc, ground, (database, now));
        self.fss.follow(FreqSection::Fss, ground, (database, now));
        self.wx.follow(FreqSection::Wx, ground, (database, now));
    }

    pub(super) fn hold(&mut self, section: FreqSection, place: usize) {
        self.held = self
            .cache(section)
            .all
            .get(place)
            .copied()
            .flatten()
            .map(|entry| (section, entry.key()));
    }

    pub(super) fn clear_hold(&mut self) {
        self.held = None;
    }

    pub(super) fn held_place(&self, section: FreqSection) -> Option<usize> {
        let (held_section, key) = self.held?;
        if held_section != section {
            return None;
        }
        self.cache(section)
            .all
            .iter()
            .flatten()
            .position(|entry| entry.key() == key)
    }

    pub(super) fn page(&self) -> NearestFrequencies {
        NearestFrequencies {
            artcc: self.artcc.view(),
            fss: self.fss.view(),
            wx: self.wx.view(),
        }
    }

    pub(super) fn count(&self, section: FreqSection) -> usize {
        self.cache(section).count()
    }

    pub(super) fn frequency(&self, section: FreqSection, place: usize) -> Option<u32> {
        self.cache(section)
            .all
            .get(place)
            .copied()
            .flatten()
            .map(|entry| entry.khz)
    }

    pub(super) fn scroll_to(&mut self, section: FreqSection, place: usize) {
        let cache = self.cache_mut(section);
        let lowest = place.saturating_add(1).saturating_sub(FREQ_SHOWN);
        let last = cache.count().saturating_sub(FREQ_SHOWN);
        cache.above = cache.above.min(last).clamp(lowest, place);
    }

    pub(super) fn first_non_empty(&self) -> Option<FreqSection> {
        FreqSection::ALL
            .into_iter()
            .find(|which| self.count(*which) > 0)
    }

    const fn cache(&self, section: FreqSection) -> &SectionCache {
        match section {
            FreqSection::Artcc => &self.artcc,
            FreqSection::Fss => &self.fss,
            FreqSection::Wx => &self.wx,
        }
    }

    const fn cache_mut(&mut self, section: FreqSection) -> &mut SectionCache {
        match section {
            FreqSection::Artcc => &mut self.artcc,
            FreqSection::Fss => &mut self.fss,
            FreqSection::Wx => &mut self.wx,
        }
    }
}

impl SectionCache {
    fn follow(
        &mut self,
        section: FreqSection,
        ground: Placed<Whereabouts>,
        (database, now): (&dyn NavDb, Time),
    ) {
        self.is_reckoned = ground.is_reckoned();
        let ground = ground.either();
        let Some(at) = ground.at else {
            self.all = [None; FREQ_MOST];
            self.asked = None;
            self.above = 0;
            return;
        };
        if self.is_to_ask(at, now) {
            self.ask(section, at, database, now);
        }
        self.put_in_order(&ground);
        let last = self.count().saturating_sub(FREQ_SHOWN);
        self.above = self.above.min(last);
    }

    fn is_to_ask(&self, at: LatLon, now: Time) -> bool {
        let is_long_ago = |failed| now.since(failed).is_none_or(|time| time >= AGAIN);
        self.asked.is_none_or(|asked| {
            asked.at.distance_nm(at) >= AGAIN_NM || asked.failed.is_some_and(is_long_ago)
        })
    }

    fn ask(&mut self, section: FreqSection, at: LatLon, database: &dyn NavDb, now: Time) {
        self.all = [None; FREQ_MOST];
        let searched = match section {
            FreqSection::Artcc => fill_radio_sites(
                &mut self.all,
                PointKind::Centre,
                FreqService::Artcc,
                at,
                database,
            ),
            FreqSection::Fss => fill_radio_sites(
                &mut self.all,
                PointKind::FlightService,
                FreqService::Fss,
                at,
                database,
            ),
            FreqSection::Wx => fill_wx(&mut self.all, at, database),
        };
        if searched.is_err() {
            self.all = [None; FREQ_MOST];
        }
        self.asked = Some(Asked {
            at,
            may_hide: searched.map_or(true, |found| found.left_out > 0),
            is_partial: searched.is_ok_and(|found| !found.covered),
            failed: searched
                .map_or(true, |found| found.left_out > 0)
                .then_some(now),
        });
    }

    fn put_in_order(&mut self, ground: &Whereabouts) {
        for slot in &mut self.all {
            if let Some(entry) = slot {
                entry.way = Ahead::straight(entry.at, ground.here(), ground.east.valid());
                if entry.far() > NEAREST_NM {
                    *slot = None;
                }
            }
        }
        self.all.sort_unstable_by(|one, other| {
            let is_empty = |slot: &Option<FrequencyEntry>| slot.is_none();
            let far = |slot: &Option<FrequencyEntry>| slot.map_or(f64::INFINITY, |e| e.far());
            let ident = |slot: &Option<FrequencyEntry>| slot.map(|e| e.ident);
            let khz = |slot: &Option<FrequencyEntry>| slot.map(|e| e.khz);
            is_empty(one)
                .cmp(&is_empty(other))
                .then_with(|| far(one).total_cmp(&far(other)))
                .then_with(|| ident(one).cmp(&ident(other)))
                .then_with(|| khz(one).cmp(&khz(other)))
        });
    }

    fn count(&self) -> usize {
        self.all.iter().filter(|slot| slot.is_some()).count()
    }

    fn view(&self) -> FrequencySection {
        let mut lines = [None; FREQ_SHOWN];
        let entries = self.all.iter().flatten().copied().skip(self.above);
        for (to, entry) in lines.iter_mut().zip(entries) {
            *to = Some(entry);
        }
        let all = self.count();
        let nobody = match &self.asked {
            None => Nobody::NoPosition,
            Some(asked) if asked.may_hide => Nobody::Unreadable,
            Some(asked) if asked.is_partial => Nobody::NoneListed,
            Some(_) => Nobody::NoneNear,
        };
        FrequencySection {
            lines: if all > 0 { Ok(lines) } else { Err(nobody) },
            above: self.above,
            all,
            is_reckoned: self.is_reckoned,
            may_lack: self.asked.is_some_and(|asked| asked.may_hide),
        }
    }
}

fn fill_radio_sites(
    out: &mut [Option<FrequencyEntry>; FREQ_MOST],
    kind: PointKind,
    service: FreqService,
    at: LatLon,
    database: &dyn NavDb,
) -> Result<Found, NavDbError> {
    let mut slots = out.iter_mut();
    database.nearest(kind, at, usize::MAX, &mut |point: &NavPoint| {
        if point.at.distance_nm(at) > NEAREST_NM {
            return ControlFlow::Break(());
        }
        let Some(khz) = point.khz else {
            return ControlFlow::Continue(());
        };
        let Some(slot) = slots.next() else {
            return ControlFlow::Break(());
        };
        *slot = Some(FrequencyEntry {
            ident: point.ident,
            name: short_name(point.name.as_str()),
            service,
            khz,
            at: point.at,
            way: Ahead::default(),
        });
        ControlFlow::Continue(())
    })
}

fn fill_wx(
    out: &mut [Option<FrequencyEntry>; FREQ_MOST],
    at: LatLon,
    database: &dyn NavDb,
) -> Result<Found, NavDbError> {
    let mut written: usize = 0;
    let mut extra_left_out: u32 = 0;
    let mut found = database.nearest(PointKind::Airport, at, usize::MAX, &mut |point| {
        if point.at.distance_nm(at) > NEAREST_NM || written >= FREQ_MOST {
            return ControlFlow::Break(());
        }
        let read = database.airport(&point.ident, &mut |airport| {
            for frequency in airport.frequencies {
                let Some(service) = FreqService::from_airport(frequency.service) else {
                    continue;
                };
                if let Some(slot) = out.get_mut(written) {
                    *slot = Some(FrequencyEntry {
                        ident: airport.point.ident,
                        name: short_name(airport.point.name.as_str()),
                        service,
                        khz: frequency.khz,
                        at: airport.point.at,
                        way: Ahead::default(),
                    });
                    written = written.saturating_add(1);
                }
            }
        });
        if read.is_err() {
            extra_left_out = extra_left_out.saturating_add(1);
        }
        if written >= FREQ_MOST {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    })?;
    found.left_out = found.left_out.saturating_add(extra_left_out);
    Ok(found)
}

/// Fits as many whole UTF-8 characters of `words` as fit in 24 bytes.
fn short_name(words: &str) -> Name<24> {
    let mut ends = words
        .char_indices()
        .rev()
        .map(|(at, letter)| at.saturating_add(letter.len_utf8()));
    let longest = ends.find_map(|end| Name::new(words.get(..end)?).ok());
    longest.unwrap_or_default()
}
