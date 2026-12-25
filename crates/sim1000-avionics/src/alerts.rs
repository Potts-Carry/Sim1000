// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The texts of crew alerts and messages.

use avionics_scales::table::{TableError, entries};

/// What sort of text it is, and with that where it stands and how it sounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// Crew alert of the highest level.
    Warning,
    /// Crew alert of the second level.
    Caution,
    /// Crew alert of the third level.
    Advisory,
    /// Crew alert of the lowest level.
    Safe,
    /// System message of the displays.
    Message,
    /// Message of the standby instrument.
    Standby,
}

impl Kind {
    fn read(word: &str) -> Option<Self> {
        match word {
            "warning" => Some(Self::Warning),
            "caution" => Some(Self::Caution),
            "advisory" => Some(Self::Advisory),
            "safe" => Some(Self::Safe),
            "message" => Some(Self::Message),
            "standby" => Some(Self::Standby),
            _ => None,
        }
    }
}

/// One text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Alert<'a> {
    /// The requirement that states it. No two have the same, while two may have the same text.
    pub row: &'a str,
    /// What sort of text it is.
    pub kind: Kind,
    /// The text, or the head of a system message. A name in braces is filled in when it is shown.
    pub text: &'a str,
    /// The sentence after the head of a system message.
    pub detail: Option<&'a str>,
    /// The option without which it cannot come.
    pub needs: Option<&'a str>,
}

/// Why the table of alerts cannot be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum AlertsError {
    /// It is no table of alerts.
    #[error(transparent)]
    Table(#[from] TableError),
    /// A kind that does not exist.
    #[error("line {line}: there is no such kind")]
    NoKind {
        /// Where.
        line: usize,
    },
}

/// Every text of the table, in its order.
pub fn alerts() -> Result<impl Iterator<Item = Result<Alert<'static>, AlertsError>>, AlertsError> {
    read(include_str!("../data/alerts.tsv"))
}

fn read(text: &str) -> Result<impl Iterator<Item = Result<Alert<'_>, AlertsError>>, AlertsError> {
    let columns = ["row", "kind", "text", "detail", "needs"];
    Ok(entries(text, columns)?.map(|entry| {
        let entry = entry?;
        let [row, kind, text, detail, needs] = entry.cells;
        let some = |cell| (cell != "-").then_some(cell);
        Ok(Alert {
            row,
            kind: Kind::read(kind).ok_or(AlertsError::NoKind { line: entry.line })?,
            text,
            detail: some(detail),
            needs: some(needs),
        })
    }))
}

#[cfg(test)]
mod tests;
