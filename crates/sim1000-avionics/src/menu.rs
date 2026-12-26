// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page menu: a list of what can be done on the page, of which the knob highlights one.
//!
//! Not here yet: a menu that is longer than its window, which scrolls.

use avionics_scales::table::{TableError, entries};

/// As many options as the window has lines.
pub const MOST_OPTIONS: usize = 15;

/// A line of the menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuOption {
    /// Its label.
    pub label: &'static str,
    /// Whether it can be chosen now. Otherwise it is subdued and the knob passes over it.
    pub is_available: bool,
}

/// A menu that is open. The default has no options.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Menu {
    /// The options from the top.
    pub options: [Option<MenuOption>; MOST_OPTIONS],
    /// Which line is highlighted, counted from the top and from zero. None when nothing can be chosen.
    pub highlighted: Option<usize>,
}

/// Why the table of menus cannot be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error(transparent)]
pub struct MenusError(#[from] TableError);

impl Menu {
    /// The menu of a page, with the first option highlighted that is available.
    pub(crate) fn of(
        group: &str,
        page: &str,
        is_available: impl Fn(&str) -> bool,
    ) -> Result<Self, MenusError> {
        let mut menu = Self::default();
        let mut places = menu.options.iter_mut();
        for option in options()? {
            let option = option?;
            if option.group != group || option.page != page {
                continue;
            }
            if let Some(place) = places.next() {
                *place = Some(MenuOption {
                    label: option.label,
                    is_available: is_available(option.label),
                });
            }
        }
        let first = menu.available().next();
        menu.highlighted = first;
        Ok(menu)
    }

    /// A menu with these options, of which each can be chosen and the first is highlighted.
    pub(crate) fn with(labels: &[&'static str]) -> Self {
        let mut menu = Self::default();
        for (place, label) in menu.options.iter_mut().zip(labels) {
            *place = Some(MenuOption {
                label,
                is_available: true,
            });
        }
        let first = menu.available().next();
        menu.highlighted = first;
        menu
    }

    /// The label that is highlighted.
    #[must_use]
    pub fn chosen(&self) -> Option<&'static str> {
        let option = self.options.get(self.highlighted?)?;
        option.map(|option| option.label)
    }

    /// Goes so many options down, or up below zero, and not beyond the first or the last. Basis of the
    /// ends: assumed, as with the pages.
    pub(crate) fn turn(&mut self, clicks: i8) {
        let place = self
            .available()
            .position(|line| Some(line) == self.highlighted);
        let last = self.available().count().saturating_sub(1);
        let to = place.map(|place| place.saturating_add_signed(isize::from(clicks)).min(last));
        let line = to.and_then(|to| self.available().nth(to));
        self.highlighted = line;
    }

    /// The lines that can be chosen.
    fn available(&self) -> impl Iterator<Item = usize> + '_ {
        let lines = self.options.iter().enumerate();
        lines.filter_map(|(line, option)| option.filter(|option| option.is_available).map(|_| line))
    }
}

/// A line of the table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Offered<'a> {
    /// The requirements that say it, with a space between.
    pub rows: &'a str,
    /// The name of the group of its page.
    pub group: &'a str,
    /// Its page, as the window of the page groups lists it.
    pub page: &'a str,
    /// Its label.
    pub label: &'a str,
}

/// Every option of every page.
pub fn options() -> Result<impl Iterator<Item = Result<Offered<'static>, MenusError>>, MenusError> {
    let columns = ["rows", "group", "page", "option"];
    let entries = entries(include_str!("../data/menus.tsv"), columns)?;
    Ok(entries.map(|entry| {
        let [rows, group, page, label] = entry?.cells;
        Ok(Offered {
            rows,
            group,
            page,
            label,
        })
    }))
}

#[cfg(test)]
mod tests;
