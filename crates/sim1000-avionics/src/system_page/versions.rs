// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page of the multi-function display with the version of each database: figure B-1 of
//! 02177-03b#updating-databases-with-sd-card-or-wireless-transceiver-card.
//!
//! Not here yet: a copy that waits for the next start, of which nobody tells, and with it all that the crew does with
//! one; and the databases of a tablet.

use avionics_base::memory::Name;

use super::{About, Databases, Shown, Told};
use crate::deck::Given;
use crate::engine_strip::is_dark;

/// The key and the option of the menu that open the window with what is said of a database.
const DETAILS_KEY: &str = "Details";
const DETAILS_OPTION: &str = "View Details";

/// What stands for a day that nobody tells.
const NO_DAY: &str = "N/A";
/// What stands in the column of a copy that is not there. Basis: assumed after what 02177-03b#fig-8-76 says while the
/// databases are loaded.
pub const NOT_AVAILABLE: &str = "Not Available";

/// The databases in the order of the page.
pub const LISTED: [About; 8] = [
    About::Navigation,
    About::Basemap,
    About::Terrain,
    About::Obstacles,
    About::Taxiways,
    About::Directory,
    About::TerminalCharts,
    About::Charts,
];

/// The words of a day or a number.
type Words = Name<24>;

/// A copy of a database that is aboard.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aboard {
    /// Its number.
    pub number: Words,
    /// The day that counts for it.
    pub day: Words,
    /// It is not good today.
    pub is_out: bool,
}

/// How the databases stand together.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// None is aboard.
    None,
    /// All that are aboard are good today, as far as anybody knows the day.
    Good,
    /// One is not.
    Out,
}

/// The lines of the window with what is said of one database.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Details {
    /// Which it is.
    pub about: About,
    /// What is said, a label and its value on each line.
    pub lines: [(&'static str, Shown); 4],
}

/// What the page shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VersionsPage {
    /// Above the list.
    pub state: State,
    /// The copy of each that is in use, in the order of [`LISTED`]. None: there is none aboard.
    pub active: [Option<Aboard>; LISTED.len()],
    /// The place of the cursor in the list, while it is on.
    pub cursor: Option<usize>,
    /// It is in the dark half of its flashing.
    pub is_dark: bool,
    /// The window that is open.
    pub details: Option<Details>,
}

/// What the display remembers of the page while it is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Open {
    cursor: Option<usize>,
    has_details: bool,
}

impl Open {
    pub(super) const fn has_cursor(&self) -> bool {
        self.cursor.is_some()
    }

    /// Pushes the knob: the window closes, or the cursor comes to the first database, or goes.
    pub(super) const fn push(&mut self) {
        if self.has_details {
            self.has_details = false;
            return;
        }
        self.cursor = match self.cursor {
            None => Some(0),
            Some(_) => None,
        };
    }

    /// Closes the window.
    pub(super) const fn close(&mut self) {
        self.has_details = false;
    }

    /// Turns either ring of the knob. Behind the window the cursor stays.
    pub(super) fn turn(&mut self, clicks: i8) {
        if let Some(place) = self.cursor.as_mut().filter(|_| !self.has_details) {
            let last = LISTED.len().saturating_sub(1);
            *place = place.saturating_add_signed(clicks.into()).min(last);
        }
    }

    /// Whether there is a database of which a window can tell more: the cursor stands on it, and none is open.
    const fn has_more(&self) -> bool {
        self.has_cursor() && !self.has_details
    }

    /// Whether a softkey is on. None: it does nothing now, or is no key of this page.
    pub(super) fn has(&self, label: &str) -> Option<bool> {
        (label == DETAILS_KEY && self.has_more()).then_some(false)
    }

    pub(super) fn offers(&self, option: &str) -> bool {
        option == DETAILS_OPTION && self.has_more()
    }

    /// Does what this softkey or this option of the menu says. False: nothing.
    pub(super) fn work(&mut self, label: &str) -> bool {
        let is_it = matches!(label, DETAILS_KEY | DETAILS_OPTION) && self.has_more();
        self.has_details |= is_it;
        is_it
    }

    pub(super) fn page(&self, given: Given<'_>) -> VersionsPage {
        let databases = Databases::of(given.database, given.readings, given.now);
        let told = |about: About| about.holds().and_then(|holds| databases.of_kind(holds));
        let active = LISTED.map(|about| told(about).and_then(Aboard::in_use));
        let mut state = State::None;
        for one in active.iter().flatten() {
            if one.is_out {
                state = State::Out;
            } else if state == State::None {
                state = State::Good;
            }
        }
        let about = self.cursor.and_then(|place| LISTED.get(place)).copied();
        VersionsPage {
            state,
            active,
            cursor: self.cursor,
            is_dark: is_dark(given.now),
            details: about
                .filter(|_| self.has_details)
                .map(|about| Details::of(about, told(about))),
        }
    }
}

impl Aboard {
    /// The one that is in use. One of which nothing is told is not there.
    fn in_use(told: &Told) -> Option<Self> {
        let day = told.expires.words.and_then(|day| short(&day));
        let number = told.number.words;
        if number.is_none() && day.is_none() {
            return None;
        }
        Some(Self {
            number: number.unwrap_or_default(),
            day: day.or_else(|| Words::new(NO_DAY).ok()).unwrap_or_default(),
            is_out: told.expires.is_out || told.effective.is_out,
        })
    }
}

/// A day as this page writes it, which leaves out the century: requirement DBM-061. Other words stay as they are.
fn short(day: &str) -> Option<Words> {
    let parts = day.rsplit_once('-');
    let parts = parts.and_then(|(day, year)| Some((day, year.strip_prefix("20")?)));
    match parts {
        Some((day, year)) => Words::written(format_args!("{day}-{year}")).ok(),
        None => Words::new(day).ok(),
    }
}

impl Details {
    fn of(about: About, told: Option<&Told>) -> Self {
        let told = told.copied().unwrap_or(Told::NOT_AVAILABLE);
        Self {
            about,
            lines: [
                ("Region", told.region),
                ("Cycle", told.number),
                ("Effective", told.effective),
                ("Expires", told.expires),
            ],
        }
    }
}

#[cfg(test)]
mod tests;
