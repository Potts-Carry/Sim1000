// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page of the multi-function display with the state of the units, the airframe and the databases:
//! 02177-03b#s1-3-system-status. The page with the versions of the databases is in [`versions`].
//!
//! Not here yet: the audio panel and the servos, of which nothing is told; the serial number and the version of a
//! unit, for which dashes stand; and the day from which on a database is not used any more.

use crate::deck::Given;
use crate::engine_strip::is_dark;
use crate::faults::Faults;
use versions::VersionsPage;

mod about;
mod databases;
mod units;
pub mod versions;

pub use about::About;
pub(crate) use databases::Told;
pub use databases::{DatabaseLine, Databases, Shown};
pub use units::ShownUnit;

/// So many units are in sight at a time: 02177-03b#fig-1-7.
pub const LINES: usize = 16;
/// So many lines of the box with the databases: 02177-03b#fig-1-7.
pub const DATABASE_LINES: usize = 13;

/// The label of the line for the checklists.
const CHECKLIST: &str = "Checklist";
/// The aircraft.
pub(crate) const TYPE: &str = "172S";
/// What the box of the airframe says without them.
const AIRFRAME: [(&str, Option<&str>); 6] = [
    ("Airframe", Some(TYPE)),
    ("SYS Software Version", Some(env!("CARGO_PKG_VERSION"))),
    ("Configuration ID", None),
    ("CRG Part Number", None),
    ("System ID", None),
    (CHECKLIST, Some("Not Available")),
];

/// What the box of the airframe says, a label and its value on each line. Nobody tells what has none, as the number of
/// the file with the checklists where the aircraft `has_checklists`.
#[must_use]
pub fn airframe(has_checklists: bool) -> [(&'static str, Option<&'static str>); 6] {
    AIRFRAME.map(|(label, value)| {
        let is_loaded = has_checklists && label == CHECKLIST;
        (label, value.filter(|_| !is_loaded))
    })
}

/// The key and the option of the menu that put the cursor on the units.
const UNITS_KEY: &str = "LRU";
const UNITS_OPTION: &str = "Select LRU";
/// The key that puts it into the box of the airframe.
const AIRFRAME_KEY: &str = "ARFRM";
/// The key and the option that let the tone be heard.
const TEST_KEY: &str = "ANN Test";
const TEST_OPTION: &str = "Enable Annunciator Test Mode";

/// The display whose databases the box shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Owner {
    /// The multi-function display.
    #[default]
    MultiFunction,
    /// The flight display.
    Flight,
}

impl Owner {
    /// The label of the softkey while the box shows its databases.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::MultiFunction => "MFD1 DB",
            Self::Flight => "PFD1 DB",
        }
    }

    /// The name of the box.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::MultiFunction => "MFD1 Database",
            Self::Flight => "PFD1 Database",
        }
    }

    const fn other(self) -> Self {
        match self {
            Self::MultiFunction => Self::Flight,
            Self::Flight => Self::MultiFunction,
        }
    }

    fn of(label: &str) -> Option<Self> {
        [Self::MultiFunction, Self::Flight]
            .into_iter()
            .find(|owner| owner.key() == label)
    }
}

/// On which line of which box the cursor stands, counted from the first of all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cursor {
    /// On a unit.
    Unit(usize),
    /// In the box of the airframe.
    Airframe(usize),
    /// In that of the databases.
    Database(usize),
}

/// What the page shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SystemPage {
    /// The units in sight.
    pub units: [Option<ShownUnit>; LINES],
    /// How many are above the first of them, and how many there are.
    pub units_of: [usize; 2],
    /// The display whose databases the box shows.
    pub owner: Owner,
    /// The lines of its databases in sight.
    pub databases: [Option<DatabaseLine>; DATABASE_LINES],
    /// How many are above the first of them, and how many there are.
    pub databases_of: [usize; 2],
    /// The cursor, while it is on.
    pub cursor: Option<Cursor>,
    /// It is in the dark half of its flashing.
    pub is_dark: bool,
}

/// Which of the two pages is shown, and how.
#[expect(
    clippy::large_enum_variant,
    reason = "nothing here allocates, and a display has one page at a time"
)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Page {
    /// That with the state of the units.
    System(SystemPage),
    /// That with the versions of the databases.
    Versions(VersionsPage),
}

/// What the display remembers of the page while it is open. Basis: assumed that it begins anew each time.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Work(Option<Kept>);

#[derive(Debug, Clone, Copy, PartialEq)]
enum Kept {
    System(Open),
    Versions(versions::Open),
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Open {
    owner: Owner,
    cursor: Option<Cursor>,
    /// How many units, and how many lines of the databases, are above the first in sight.
    above: [usize; 2],
    /// How many lines the databases have.
    lines: usize,
    /// The crew has asked for the tone since the step began.
    sounds: bool,
}

impl Work {
    /// The page with this title is opened.
    pub(crate) fn turn_to(&mut self, title: &str) {
        self.0 = match title {
            "System Status" => Some(Kept::System(Open::default())),
            "Databases" => Some(Kept::Versions(versions::Open::default())),
            _ => None,
        };
    }

    const fn open(&self) -> Option<&Open> {
        match &self.0 {
            Some(Kept::System(open)) => Some(open),
            _ => None,
        }
    }

    const fn open_mut(&mut self) -> Option<&mut Open> {
        match &mut self.0 {
            Some(Kept::System(open)) => Some(open),
            _ => None,
        }
    }

    /// Goes on with what there is aboard now.
    pub(crate) fn follow(&mut self, given: Given<'_>) {
        if let Some(open) = self.open_mut() {
            open.lines = open.databases(given).lines();
            open.turn(0);
        }
    }

    /// Forgets what was asked in the step before.
    pub(crate) const fn begin_step(&mut self) {
        if let Some(open) = self.open_mut() {
            open.sounds = false;
        }
    }

    /// Whether the crew has asked for the tone in this step.
    pub(crate) fn sounds(&self) -> bool {
        self.open().is_some_and(|open| open.sounds)
    }

    pub(crate) fn page(&self, given: Given<'_>, faults: Faults) -> Option<Page> {
        Some(match self.0? {
            Kept::System(open) => Page::System(open.page(given, faults)),
            Kept::Versions(open) => Page::Versions(open.page(given)),
        })
    }

    /// Whether the knob belongs to the page.
    pub(crate) const fn has_cursor(&self) -> bool {
        match self.0 {
            Some(Kept::System(open)) => open.cursor.is_some(),
            Some(Kept::Versions(open)) => open.has_cursor(),
            None => false,
        }
    }

    /// Pushes the knob: the cursor comes to the units, or goes. Basis of the second: assumed.
    pub(crate) fn push(&mut self) {
        match &mut self.0 {
            Some(Kept::System(open)) => {
                open.cursor = match open.cursor {
                    None => Some(Cursor::Unit(0)),
                    Some(_) => None,
                };
                open.turn(0);
            }
            Some(Kept::Versions(open)) => open.push(),
            None => {}
        }
    }

    /// Whether a softkey is on. None: it is no key of this page, or not there now.
    pub(crate) fn has(&self, label: &str) -> Option<bool> {
        let open = match self.0? {
            Kept::System(open) => open,
            Kept::Versions(open) => return open.has(label),
        };
        Some(match label {
            UNITS_KEY => matches!(open.cursor, Some(Cursor::Unit(_))),
            AIRFRAME_KEY => matches!(open.cursor, Some(Cursor::Airframe(_))),
            TEST_KEY => false,
            _ if label == open.owner.key() => matches!(open.cursor, Some(Cursor::Database(_))),
            _ => return None,
        })
    }

    /// Whether it is the key for the databases of the other display, which is not there.
    pub(crate) fn hides(&self, label: &str) -> bool {
        let of = Owner::of(label);
        self.open()
            .is_some_and(|open| of == Some(open.owner.other()))
    }

    /// Whether an option of the menu is one of this page.
    pub(crate) fn offers(&self, option: &str) -> bool {
        match self.0 {
            Some(Kept::System(_)) => matches!(option, UNITS_OPTION | TEST_OPTION),
            Some(Kept::Versions(open)) => open.offers(option),
            None => false,
        }
    }

    /// Does what this softkey or this option of the menu says. False: that is not of this page.
    pub(crate) fn work(&mut self, label: &str) -> bool {
        let open = match &mut self.0 {
            Some(Kept::System(open)) => open,
            Some(Kept::Versions(open)) => return open.work(label),
            None => return false,
        };
        match label {
            UNITS_KEY | UNITS_OPTION => open.cursor = Some(Cursor::Unit(0)),
            AIRFRAME_KEY => open.cursor = Some(Cursor::Airframe(0)),
            TEST_KEY | TEST_OPTION => open.sounds = true,
            _ if Owner::of(label).is_some() => {
                if matches!(open.cursor, Some(Cursor::Database(_))) {
                    open.owner = open.owner.other();
                }
                open.cursor = Some(Cursor::Database(0));
            }
            _ => return false,
        }
        open.turn(0);
        true
    }

    /// Turns either ring of the knob: on to another line of the box.
    pub(crate) fn turn(&mut self, clicks: i8) {
        match &mut self.0 {
            Some(Kept::System(open)) => open.turn(clicks),
            Some(Kept::Versions(open)) => open.turn(clicks),
            None => {}
        }
    }

    /// Takes back, which closes the window.
    pub(crate) const fn clear(&mut self) {
        if let Some(Kept::Versions(open)) = &mut self.0 {
            open.close();
        }
    }

    /// Confirms: on to the next line, or the window closes.
    pub(crate) fn confirm(&mut self) {
        match &mut self.0 {
            Some(Kept::System(open)) => open.turn(1),
            Some(Kept::Versions(open)) => open.close(),
            None => {}
        }
    }
}

impl Open {
    fn databases(&self, given: Given<'_>) -> Databases {
        // Both displays have the same, and both work while this page is shown: requirement SYS-405.
        Databases::of(given.database, given.readings, given.now)
    }

    fn page(&self, given: Given<'_>, faults: Faults) -> SystemPage {
        let [units, databases] = self.above;
        SystemPage {
            units: units::in_sight(given, faults, units),
            units_of: [units, units::COUNT],
            owner: self.owner,
            databases: self.databases(given).in_sight(databases),
            databases_of: [databases, self.lines],
            cursor: self.cursor,
            is_dark: is_dark(given.now),
        }
    }

    /// Goes so many lines on, and keeps the line of the cursor in sight.
    fn turn(&mut self, clicks: i8) {
        let on = |line: usize, lines: usize| {
            line.saturating_add_signed(clicks.into())
                .min(lines.saturating_sub(1))
        };
        let [units, databases] = &mut self.above;
        match &mut self.cursor {
            Some(Cursor::Unit(line)) => {
                *line = on(*line, units::COUNT);
                *units = above(*units, *line, LINES);
            }
            Some(Cursor::Airframe(line)) => *line = on(*line, AIRFRAME.len()),
            Some(Cursor::Database(line)) => {
                *line = on(*line, self.lines);
                *databases = above(*databases, *line, DATABASE_LINES);
            }
            None => {}
        }
        // The databases of the other display may have fewer lines.
        *databases = (*databases).min(self.lines.saturating_sub(DATABASE_LINES));
    }
}

/// How many lines are above the first in sight, so that this `line` is one of those `in_sight`.
fn above(above: usize, line: usize, in_sight: usize) -> usize {
    let least = line.saturating_add(1).saturating_sub(in_sight);
    above.max(least).min(line)
}

#[cfg(test)]
mod tests;
