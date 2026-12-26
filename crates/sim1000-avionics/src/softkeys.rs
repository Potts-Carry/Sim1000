// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The softkeys of both displays: levels, the keys of a level, what a press does.

pub mod levels;

use core::ops::RangeInclusive;

use avionics_scales::table::{TableError, entries};

/// The slots of a display, from the left.
pub const SLOTS: RangeInclusive<u8> = 1..=12;

/// The level a page begins with.
pub const TOP: &str = "Top";

/// The page of the flight display in normal operation.
pub const NORMAL: &str = "Normal";

/// The page of the flight display in reversion.
pub const REVERSION: &str = "Reversion";

/// What a screen shows; in reversion both screens show the flight display.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Display {
    /// The flight display.
    Flight,
    /// The multi-function display.
    MultiFunction,
}

impl Display {
    /// Both displays.
    pub const ALL: [Self; 2] = [Self::Flight, Self::MultiFunction];

    /// The short name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Flight => "PFD",
            Self::MultiFunction => "MFD",
        }
    }

    /// Its number among the units of its kind, from the left.
    pub const fn number(self) -> u8 {
        match self {
            Self::Flight => 1,
            Self::MultiFunction => 2,
        }
    }
}

/// What a press does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind<'a> {
    /// Turns something on or off, which its bar shows.
    Switch,
    /// Takes the next of these words, with a slash between; the first follows the last.
    Choice(&'a str),
    /// Opens the level of this name. The key of the level that is open is highlighted.
    Level(&'a str),
    /// Does something else.
    Do,
}

/// One softkey.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Key<'a> {
    /// The requirements that name it, with a space between.
    pub rows: &'a str,
    /// The display it is on, or both.
    pub display: Option<Display>,
    /// The page it is on, or every one: [`NORMAL`], [`REVERSION`], or a page of the multi-function
    /// display by its group and name, as in `Map - Navigation Map`, whatever title it shows.
    pub page: Option<&'a str>,
    /// The level it stands in, or every one.
    pub level: Option<&'a str>,
    /// Its place, one of [`SLOTS`].
    pub slot: u8,
    /// Its label at rest.
    pub label: &'a str,
    /// What a press does.
    pub kind: Kind<'a>,
    /// Whether a bar under the label shows on and off.
    pub bar: bool,
    /// The option without which it is not there.
    pub needs: Option<&'a str>,
}

impl Key<'_> {
    /// Whether it stands in this level of this page, if its option is there.
    pub fn is_on(&self, display: Display, page: &str, level: &str) -> bool {
        self.display.is_none_or(|on| on == display)
            && self.page.is_none_or(|on| on == page)
            && self.level.is_none_or(|on| on == level)
    }
}

/// Why the table of softkeys cannot be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum SoftkeysError {
    /// It is no table of softkeys.
    #[error(transparent)]
    Table(#[from] TableError),
    /// A display that does not exist.
    #[error("line {line}: there is no such display")]
    NoDisplay {
        /// Where.
        line: usize,
    },
    /// A slot that does not exist.
    #[error("line {line}: there is no such slot")]
    NoSlot {
        /// Where.
        line: usize,
    },
    /// A kind that does not exist, or one that does not go with the level or the words beside it.
    #[error("line {line}: there is no such kind with this level and these choices")]
    NoKind {
        /// Where.
        line: usize,
    },
    /// Neither with a bar nor without one, or not as its kind has it.
    #[error("line {line}: a switch has a bar, `do` has none, and the others say `bar` or `-`")]
    NoBar {
        /// Where.
        line: usize,
    },
}

/// Every softkey, level by level from the left.
pub fn keys() -> Result<impl Iterator<Item = Result<Key<'static>, SoftkeysError>>, SoftkeysError> {
    read(include_str!("../data/softkeys.tsv"))
}

/// The page of the multi-function display with this group and name, as [`Key::page`] has it. A page
/// without softkeys of its own is its name alone, which no key has.
pub fn page_with_keys(group: &str, name: &'static str) -> Result<&'static str, SoftkeysError> {
    for key in keys()? {
        if let Some(page) = key?.page
            && page.split_once(" - ") == Some((group, name))
        {
            return Ok(page);
        }
    }
    Ok(name)
}

fn read(text: &str) -> Result<impl Iterator<Item = Result<Key<'_>, SoftkeysError>>, SoftkeysError> {
    let columns = [
        "rows", "display", "page", "level", "slot", "label", "kind", "to", "choices", "bar",
        "needs",
    ];
    Ok(entries(text, columns)?.map(|entry| {
        let entry = entry?;
        let line = entry.line;
        let [
            rows,
            display,
            page,
            level,
            slot,
            label,
            kind,
            to,
            choices,
            bar,
            needs,
        ] = entry.cells;
        let any = |cell| (cell != "-").then_some(cell);
        let display = any(display).map(|name| {
            let known = Display::ALL.into_iter().find(|known| known.name() == name);
            known.ok_or(SoftkeysError::NoDisplay { line })
        });
        let kind = self::kind(kind, to, choices).ok_or(SoftkeysError::NoKind { line })?;
        Ok(Key {
            rows,
            display: display.transpose()?,
            page: any(page),
            level: any(level),
            slot: self::slot(slot).ok_or(SoftkeysError::NoSlot { line })?,
            label,
            kind,
            bar: self::bar(bar, kind).ok_or(SoftkeysError::NoBar { line })?,
            needs: any(needs),
        })
    }))
}

/// The number of a slot, written without a sign or a zero before it.
fn slot(cell: &str) -> Option<u8> {
    let plain = cell.starts_with(|c| matches!(c, '1'..='9'));
    cell.parse()
        .ok()
        .filter(|slot| plain && SLOTS.contains(slot))
}

fn kind<'a>(kind: &str, to: &'a str, choices: &'a str) -> Option<Kind<'a>> {
    match (kind, to, choices) {
        ("switch", "-", "-") => Some(Kind::Switch),
        ("choice", "-", words)
            if words.contains('/') && words.split('/').all(|w| !w.is_empty()) =>
        {
            Some(Kind::Choice(words))
        }
        ("level", level, "-") if level != "-" => Some(Kind::Level(level)),
        ("do", "-", "-") => Some(Kind::Do),
        _ => None,
    }
}

/// What is on or off by a press is a switch, so a key that does something else has no bar.
fn bar(cell: &str, kind: Kind<'_>) -> Option<bool> {
    match cell {
        "bar" => (kind != Kind::Do).then_some(true),
        "-" => (kind != Kind::Switch).then_some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
