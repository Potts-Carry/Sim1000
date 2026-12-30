// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page with the airspaces around the aircraft: 02177-03b#s5-4-viewing-nearest-airspace-information.
//!
//! Not here yet: the boundaries on its map.

use core::ops::ControlFlow;

use avionics_base::navdata::{AirportFrequency, AirspaceId, Found, NavDb, NavDbError};

use crate::deck::Given;
use crate::engine_strip::Counted;
use crate::nearest::Nobody;
use crate::nearest::airspaces::{MOST, NearAirspace};
use crate::waypoint::may_hide;
use crate::waypoint_page::{ShownFrequency, shown_frequency};

/// So many airspaces are in sight at a time, and so many frequencies: 02177-03b#fig-5-36.
pub const AIRSPACES: usize = 3;
/// The frequencies.
pub const SENT: usize = 4;

/// Where the cursor of the page stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AirspaceCursor {
    /// On the airspace that is selected.
    Airspace,
    /// On a frequency, counted from the first of all.
    Frequency(usize),
}

impl AirspaceCursor {
    /// Where a softkey or an option of the menu puts it.
    fn of(label: &str) -> Option<Self> {
        Some(match label {
            "Alerts" | "Select Alerts Window" => Self::Airspace,
            "FREQ" | "Select Frequency Window" => Self::Frequency(0),
            _ => return None,
        })
    }
}

/// The frequencies of whoever controls the airspace that is selected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SentList {
    /// Those that are in sight.
    pub lines: [Option<ShownFrequency>; SENT],
    /// How many are above the first of them.
    pub above: usize,
    /// How many there are.
    pub all: usize,
    /// There may be more, which cannot be read.
    pub is_unreadable: bool,
}

/// What the page shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AirspacesPage {
    /// The airspaces that are in sight.
    pub lines: Result<[Option<NearAirspace>; AIRSPACES], Nobody>,
    /// How many are above the first of them.
    pub above: usize,
    /// How many there are.
    pub all: usize,
    /// Which one is selected, counted from the first of all.
    pub selected: usize,
    /// There may be more of them.
    pub may_lack: bool,
    /// The place of the aircraft is only reckoned.
    pub is_reckoned: bool,
    /// The one that is selected.
    pub told: Option<NearAirspace>,
    /// Its frequencies.
    pub sent: SentList,
    /// The cursor, while it is on.
    pub cursor: Option<AirspaceCursor>,
    /// It is in the dark half of its flashing.
    pub is_dark: bool,
}

/// What the display remembers of the page. Basis: assumed, as for the waypoints, that it begins with the first airspace
/// each time and stays with the one at which the cursor has been.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Open {
    order: [Option<AirspaceId>; MOST],
    held: Option<AirspaceId>,
    above: usize,
    cursor: Option<AirspaceCursor>,
    /// Of which airspace `page.sent` is, and how many of them are above.
    of: Option<(AirspaceId, usize)>,
    sent_above: usize,
    page: AirspacesPage,
}

impl Open {
    pub(super) const fn new() -> Self {
        Self {
            order: [None; MOST],
            held: None,
            above: 0,
            cursor: None,
            of: None,
            sent_above: 0,
            page: AirspacesPage {
                lines: Err(Nobody::NoPosition),
                above: 0,
                all: 0,
                selected: 0,
                may_lack: false,
                is_reckoned: false,
                told: None,
                sent: SentList {
                    lines: [None; SENT],
                    above: 0,
                    all: 0,
                    is_unreadable: false,
                },
                cursor: None,
                is_dark: false,
            },
        }
    }

    pub(super) const fn page(&self) -> AirspacesPage {
        self.page
    }

    pub(super) fn follow(&mut self, given: Given<'_>, counted: &Counted) {
        let near = &counted.airspaces;
        self.order = [None; MOST];
        for (to, one) in self.order.iter_mut().zip(near.all()) {
            *to = Some(one.id);
        }
        let all = near.all().count();
        if self.place(self.held).is_none() {
            // The cursor falls back to the list, where another airspace is selected now.
            let is_on = self.cursor.is_some() && all > 0;
            self.cursor = is_on.then_some(AirspaceCursor::Airspace);
            self.held = is_on.then(|| self.first()).flatten();
            self.sent_above = 0;
        }
        let selected = self.place(self.held).unwrap_or_default();
        let told = near.all().nth(selected).copied();
        self.ask(told.map(|told| told.id), given.database);
        self.above = shown(self.above, AIRSPACES, selected).min(all.saturating_sub(AIRSPACES));
        let mut lines = [None; AIRSPACES];
        for (to, one) in lines.iter_mut().zip(near.all().skip(self.above)) {
            *to = Some(*one);
        }
        self.page = AirspacesPage {
            lines: if all > 0 {
                Ok(lines)
            } else {
                Err(near.nobody())
            },
            above: self.above,
            all,
            selected,
            may_lack: near.may_lack() && all > 0,
            is_reckoned: near.is_reckoned(),
            told,
            sent: self.page.sent,
            cursor: self.cursor,
            is_dark: false,
        };
    }

    /// Asks for the frequencies, where they are not those of this airspace yet.
    fn ask(&mut self, id: Option<AirspaceId>, database: &dyn NavDb) {
        let of = id.map(|id| (id, self.sent_above));
        if self.of != of {
            self.of = of;
            self.page.sent =
                of.map_or_else(SentList::default, |(id, above)| sent(id, above, database));
        }
        if let Some(AirspaceCursor::Frequency(place)) = self.cursor
            && place >= self.page.sent.all
        {
            self.cursor = Some(AirspaceCursor::Airspace);
        }
    }

    fn first(&self) -> Option<AirspaceId> {
        self.order.first().copied().flatten()
    }

    /// The place of this one in the list. The first one is selected as long as the crew has chosen none.
    fn place(&self, of: Option<AirspaceId>) -> Option<usize> {
        let of = of?;
        self.order.iter().position(|one| *one == Some(of))
    }

    pub(super) const fn has_cursor(&self) -> bool {
        self.cursor.is_some()
    }

    pub(super) fn push(&mut self) {
        let is_wanted = self.cursor.is_none();
        self.put(is_wanted.then_some(AirspaceCursor::Airspace));
    }

    pub(super) fn offers(&self, label: &str) -> bool {
        AirspaceCursor::of(label).is_some_and(|to| self.has(to))
    }

    pub(super) fn go_to(&mut self, label: &str) {
        self.put(AirspaceCursor::of(label));
    }

    fn has(&self, at: AirspaceCursor) -> bool {
        match at {
            AirspaceCursor::Airspace => self.first().is_some(),
            AirspaceCursor::Frequency(place) => place < self.page.sent.all,
        }
    }

    /// Puts the cursor there, where there is something. The airspace that is selected then stays so when another one
    /// comes before it.
    fn put(&mut self, to: Option<AirspaceCursor>) {
        self.cursor = to.filter(|to| self.has(*to));
        if self.cursor.is_some() {
            self.held = self.held.or(self.first());
        }
        self.scroll();
    }

    /// Turns either ring: on to another airspace or frequency.
    pub(super) fn turn(&mut self, clicks: i8) {
        let moved = |place: usize, all: usize| {
            let last = all.saturating_sub(1);
            place.saturating_add_signed(isize::from(clicks)).min(last)
        };
        match self.cursor {
            Some(AirspaceCursor::Airspace) => {
                let all = self.order.iter().flatten().count();
                let to = moved(self.place(self.held).unwrap_or_default(), all);
                let to = self.order.get(to).copied().flatten();
                if to != self.held {
                    self.held = to;
                    self.sent_above = 0;
                }
            }
            Some(AirspaceCursor::Frequency(place)) => {
                let to = moved(place, self.page.sent.all);
                self.cursor = Some(AirspaceCursor::Frequency(to));
            }
            None => {}
        }
        self.scroll();
    }

    pub(super) fn enter(&mut self) {
        if self.cursor == Some(AirspaceCursor::Airspace) {
            self.turn(1);
        }
    }

    pub(super) fn frequency(&self) -> Option<u32> {
        let Some(AirspaceCursor::Frequency(place)) = self.cursor else {
            return None;
        };
        let line = place.checked_sub(self.page.sent.above)?;
        Some(self.page.sent.lines.get(line)?.as_ref()?.khz)
    }

    fn scroll(&mut self) {
        if let Some(AirspaceCursor::Frequency(place)) = self.cursor {
            self.sent_above = shown(self.sent_above, SENT, place);
        }
    }
}

/// How many are above the first of so many lines, so that the one at this place is in sight.
fn shown(above: usize, lines: usize, place: usize) -> usize {
    let lowest = place.saturating_add(1).saturating_sub(lines);
    above.clamp(lowest, place)
}

/// The frequencies of this airspace, but for the first `above`.
fn sent(id: AirspaceId, above: usize, database: &dyn NavDb) -> SentList {
    let mut list = SentList {
        above,
        ..SentList::default()
    };
    let mut take = |frequency: &AirportFrequency<'_>| {
        let line = list.all.checked_sub(above);
        if let Some(to) = line.and_then(|line| list.lines.get_mut(line)) {
            *to = Some(shown_frequency(frequency));
        }
        list.all = list.all.saturating_add(1);
        ControlFlow::Continue(())
    };
    let searched = database.airspace_frequencies(id, usize::MAX, &mut take);
    list.is_unreadable = is_unreadable(searched);
    list
}

fn is_unreadable(searched: Result<Found, NavDbError>) -> bool {
    searched.map_or_else(may_hide, |found| found.left_out > 0)
}
