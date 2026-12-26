// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the flight display keeps and what it clears away at an unusual attitude.
//!
//! A display that clears itself keeps what the crew needs to get back to a usual attitude.

use avionics_base::readings::Attitude;
use avionics_scales::table::{TableError, entries};

/// What becomes of a part of the display.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Fate {
    /// It is shown.
    Stays,
    /// It can be there, as at any other time.
    May,
    /// It is not shown and its softkey is disabled, until the attitude is usual again.
    Goes,
    /// It is a window that is closed when the attitude becomes unusual. Its softkey is disabled until the
    /// attitude is usual again, except that of a window that is also [`Fate::May`].
    Closes,
}

impl Fate {
    fn read(word: &str) -> Option<Self> {
        match word {
            "stays" => Some(Self::Stays),
            "may" => Some(Self::May),
            "goes" => Some(Self::Goes),
            "closes" => Some(Self::Closes),
            _ => None,
        }
    }
}

/// A part of the flight display.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Part<'a> {
    /// The requirement that names it.
    pub row: &'a str,
    /// What it is called there.
    pub name: &'a str,
    /// What becomes of it.
    pub fate: Fate,
}

/// Why the table cannot be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum PartsError {
    /// It is no table of parts.
    #[error(transparent)]
    Table(#[from] TableError),
    /// A fate that does not exist.
    #[error("line {line}: nothing of this kind becomes of a part")]
    NoFate {
        /// Where.
        line: usize,
    },
}

/// From more pitch up, more pitch down and more bank on an attitude is unusual, in degrees:
/// 02177-03b#s2-5-unusual-attitudes.
const UP: f64 = 30.0;
const DOWN: f64 = -20.0;
const BANK: f64 = 65.0;
/// So many degrees within each limit it is usual again. Basis: assumed. Without it an attitude that
/// trembles about a limit would switch the display to and fro.
const MARGIN: f64 = 2.0;

/// The softkeys of the first level that do nothing at an unusual attitude. They belong to what goes, or lead
/// to it.
pub(crate) const DISABLED: [&str; 6] = [
    "Map/HSI", "TFC Map", "PFD Opt", "XPDR", "TMR/REF", "Nearest",
];

/// Whether an attitude is unusual, after it was so or not. One that nobody knows is not.
pub(crate) fn is_unusual(attitude: &Attitude, was: bool) -> bool {
    let within = if was { MARGIN } else { 0.0 };
    let pitch = attitude.pitch.valid().map(|pitch| pitch.0);
    let bank = attitude.bank.valid().map(|bank| bank.0);
    pitch.is_some_and(|pitch| pitch > UP - within || pitch < DOWN + within)
        || bank.is_some_and(|bank| bank.abs() > BANK - within)
}

/// Every part that the originals name. One that is not here has no rule.
pub fn parts() -> Result<impl Iterator<Item = Result<Part<'static>, PartsError>>, PartsError> {
    read(include_str!("../data/unusual-attitude.tsv"))
}

fn read(text: &str) -> Result<impl Iterator<Item = Result<Part<'_>, PartsError>>, PartsError> {
    Ok(entries(text, ["row", "part", "fate"])?.map(|entry| {
        let entry = entry?;
        let [row, name, fate] = entry.cells;
        let fate = Fate::read(fate).ok_or(PartsError::NoFate { line: entry.line })?;
        Ok(Part { row, name, fate })
    }))
}

#[cfg(test)]
mod tests;
