// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the multi-function display says when it gets its power, until the crew has read it: which databases it has and
//! how long they are good, 02177-03b#fig-8-72.
//!
//! It comes each time after the display was dark. A deck that begins with the display on has not seen it start, so
//! there the pages are open at once. Basis of both: assumed, requirement DBM-085.
//!
//! Not here yet: the day from which on a database is not used any more, which none of them tells.

use avionics_base::memory::Name;

use super::{Given, Lent};
use crate::engine_strip::Counted;
use crate::setup::Intensity;
use crate::system_page::{About, Databases, Told};
use crate::unit::Act;

/// The softkey at the right end of the row.
const RIGHTMOST: u8 = 12;
/// What is said of a database that is not there, or of which nobody tells a day.
const NONE: &str = "N/A";
/// What is said of a file that cannot be used.
const INVALID: &str = "Invalid";
/// What is said of checklists whose file has no name. Basis: assumed, after what the page with the units says of an
/// aircraft that has none.
const AVAILABLE: &str = "Available";

/// The words of a line.
type Words = Name<72>;

/// What is said of one thing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Line {
    /// What it is about.
    pub about: About,
    /// What is said.
    pub says: Words,
    /// The database is not good on this day.
    pub is_out: bool,
}

/// The page.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StartPage {
    /// The list, from the top.
    pub lines: [Line; About::ALL.len()],
    /// The aircraft has what keeps it away from its limits, and the page says so.
    pub is_protected: bool,
    /// How bright the screen is.
    pub intensity: Intensity,
    is_read: bool,
}

impl Default for StartPage {
    fn default() -> Self {
        let line = |about| Line {
            about,
            says: words(NONE),
            is_out: false,
        };
        Self {
            lines: About::ALL.map(line),
            is_protected: false,
            intensity: Intensity::FULL,
            is_read: false,
        }
    }
}

impl StartPage {
    /// The crew has read it, and the display goes on to its pages.
    pub(super) const fn is_read(&self) -> bool {
        self.is_read
    }

    /// Does what a hand does on the bezel.
    pub(super) const fn work(&mut self, act: Act) {
        if matches!(act, Act::Enter | Act::Softkey(RIGHTMOST)) {
            self.is_read = true;
        }
    }

    /// Shows what there is now.
    pub(super) fn show(
        &mut self,
        given: Given<'_>,
        counted: &Counted,
        lent: &Lent<'_>,
        intensity: Intensity,
    ) {
        let databases = Databases::of(given.database, given.readings, given.now);
        for line in &mut self.lines {
            let told = line
                .about
                .holds()
                .and_then(|holds| databases.of_kind(holds));
            (line.says, line.is_out) = match (line.about, told) {
                (About::Aircraft, _) => {
                    let version = format_args!("System {}", env!("CARGO_PKG_VERSION"));
                    (Words::written(version).unwrap_or_default(), false)
                }
                (About::Checklists, _) => (words(file(lent)), false),
                (About::Crew, _) => {
                    let profiles = &counted.profiles;
                    (words(profiles.name(profiles.active())), false)
                }
                (about, Some(told)) => said(about, told),
                (_, None) => (words(NONE), false),
            };
        }
        self.is_protected = counted.protections.stability.is_some();
        self.intensity = intensity;
    }
}

/// These words. The longest that there are fit.
fn words(all: &str) -> Words {
    Words::new(all).unwrap_or_default()
}

/// What is said of a database, and whether it is not good today. The heights of the ground have a number, because they
/// stay good, and the charts beneath the maps the day from which on they are.
fn said(about: About, told: &Told) -> (Words, bool) {
    let (before, day) = match about {
        About::Terrain => ("", &told.number),
        About::Charts => ("Date: ", &told.effective),
        _ => ("Expires ", &told.expires),
    };
    let says = day.words.and_then(|day| {
        let day = day.as_str();
        Words::written(format_args!("{before}{day}")).ok()
    });
    let is_out = told.effective.is_out || told.expires.is_out;
    says.map_or((words(NONE), false), |says| (says, is_out))
}

/// What is said of the checklists.
fn file<'a>(lent: &Lent<'a>) -> &'a str {
    match lent.checklists.map(|lists| lists.file()) {
        Some("") => AVAILABLE,
        Some(name) => name,
        None if lent.has_bad_checklists => INVALID,
        None => NONE,
    }
}

#[cfg(test)]
mod tests;
