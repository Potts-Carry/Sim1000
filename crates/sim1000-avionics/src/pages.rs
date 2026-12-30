// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The pages of the multi-function display: groups, pages in a group, titles of a page.

use avionics_scales::table::{TableError, entries};

/// A group of pages, in the order of the large knob.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Group {
    /// Maps.
    Map,
    /// Waypoints.
    Waypoint,
    /// What fits no other group.
    Auxiliary,
    /// Flight plans.
    FlightPlan,
    /// What is nearest.
    Nearest,
    /// The checklists, which are there only with a file that has some.
    Checklists,
}

impl Group {
    /// Every group.
    pub const ALL: &'static [Self] = &[
        Self::Map,
        Self::Waypoint,
        Self::Auxiliary,
        Self::FlightPlan,
        Self::Nearest,
        Self::Checklists,
    ];

    /// The name on its tab and before the title of its pages.
    pub fn name(self) -> &'static str {
        match self {
            Self::Map => "Map",
            Self::Waypoint => "WPT",
            Self::Auxiliary => "Aux",
            Self::FlightPlan => "FPL",
            Self::Nearest => "NRST",
            Self::Checklists => "CHKLST",
        }
    }
}

/// One title of a page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Title<'a> {
    /// The requirements that name it, with a space between.
    pub rows: &'a str,
    /// The group of its page.
    pub group: Group,
    /// Its page, as the window of the page groups lists it.
    pub page: &'a str,
    /// The title itself.
    pub title: &'a str,
    /// The softkey that brings it.
    pub softkey: Option<&'a str>,
    /// The source of the weather that brings it.
    pub source: Option<&'a str>,
    /// The option without which it is not there.
    pub needs: Option<&'a str>,
}

/// Why the table of pages cannot be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum PagesError {
    /// It is no table of titles.
    #[error(transparent)]
    Table(#[from] TableError),
    /// A group that does not exist.
    #[error("line {line}: there is no such group")]
    NoGroup {
        /// Where.
        line: usize,
    },
}

/// Every title, in the order of the knobs.
pub fn titles() -> Result<impl Iterator<Item = Result<Title<'static>, PagesError>>, PagesError> {
    read(include_str!("../data/pages.tsv"))
}

/// The first title of every page in `group`, in the order of the small knob. A title is there when the
/// option that it needs is `installed`.
pub fn pages(
    group: Group,
    installed: impl Fn(&str) -> bool,
) -> Result<impl Iterator<Item = Result<Title<'static>, PagesError>>, PagesError> {
    let mut last = None;
    Ok(titles()?.filter(move |title| {
        let Ok(title) = title else {
            return true;
        };
        let there = title.group == group && title.needs.is_none_or(&installed);
        there && last.replace(title.page) != Some(title.page)
    }))
}

fn read(text: &str) -> Result<impl Iterator<Item = Result<Title<'_>, PagesError>>, PagesError> {
    let columns = [
        "rows", "group", "page", "title", "softkey", "source", "needs",
    ];
    Ok(entries(text, columns)?.map(|entry| {
        let entry = entry?;
        let [rows, group, page, title, softkey, source, needs] = entry.cells;
        let group = Group::ALL.iter().find(|known| known.name() == group);
        let some = |cell| (cell != "-").then_some(cell);
        Ok(Title {
            rows,
            group: *group.ok_or(PagesError::NoGroup { line: entry.line })?,
            page,
            title,
            softkey: some(softkey),
            source: some(source),
            needs: some(needs),
        })
    }))
}

#[cfg(test)]
mod tests;
