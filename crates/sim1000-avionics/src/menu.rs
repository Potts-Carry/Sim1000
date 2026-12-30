// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page menu: a list of what can be done on the page, of which the knob highlights one.

use avionics_scales::table::{TableError, entries};

/// As many options as the longest menu has.
pub const MOST_OPTIONS: usize = 18;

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
    /// The labels from the top, and apart from them which can be chosen: so it is smaller by a quarter.
    labels: [Option<&'static str>; MOST_OPTIONS],
    are_available: [bool; MOST_OPTIONS],
    /// Which line is highlighted, counted from the top and from zero. None when nothing can be chosen.
    pub highlighted: Option<usize>,
    /// The cursor is in the dark half of its flashing.
    pub is_dark: bool,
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
        let mut line = 0_usize;
        for option in options()? {
            let option = option?;
            if option.group == group && option.page == page {
                menu.put(line, option.label, is_available(option.label));
                line = line.saturating_add(1);
            }
        }
        let first = menu.available().next();
        menu.highlighted = first;
        Ok(menu)
    }

    /// A menu with these options, of which each can be chosen and the first is highlighted.
    pub(crate) fn with(labels: &[&'static str]) -> Self {
        let options = labels.iter().map(|label| MenuOption {
            label,
            is_available: true,
        });
        let mut menu = Self::new(options, None);
        let first = menu.available().next();
        menu.highlighted = first;
        menu
    }

    /// A menu with these options, of which the one at this line is highlighted. What is more than a menu can
    /// have is left out.
    #[must_use]
    pub fn new(options: impl IntoIterator<Item = MenuOption>, highlighted: Option<usize>) -> Self {
        let mut menu = Self {
            highlighted,
            ..Self::default()
        };
        for (line, option) in options.into_iter().enumerate() {
            menu.put(line, option.label, option.is_available);
        }
        menu
    }

    fn put(&mut self, line: usize, label: &'static str, is_available: bool) {
        let places = self
            .labels
            .get_mut(line)
            .zip(self.are_available.get_mut(line));
        if let Some((place, is_so)) = places {
            (*place, *is_so) = (Some(label), is_available);
        }
    }

    /// Gives the option with one label another, where there is one.
    pub(crate) fn rename(&mut self, from: &str, to: &'static str) {
        let mut labels = self.labels.iter_mut().flatten();
        if let Some(label) = labels.find(|label| **label == from) {
            *label = to;
        }
    }

    /// The options from the top.
    pub fn options(&self) -> impl Iterator<Item = MenuOption> + '_ {
        let labels = self.labels.iter().flatten();
        let lines = labels.zip(&self.are_available);
        lines.map(|(label, is_available)| MenuOption {
            label,
            is_available: *is_available,
        })
    }

    /// The label that is highlighted.
    #[must_use]
    pub fn chosen(&self) -> Option<&'static str> {
        *self.labels.get(self.highlighted?)?
    }

    /// How many options are above the first that is shown, in a window with room for so many `lines`. The
    /// list moves no further than what is highlighted needs. With the last one highlighted that can be
    /// chosen, though, those below come too, as nothing else would show them. Basis: assumed.
    #[must_use]
    pub fn above(&self, lines: usize) -> usize {
        let most = self.options().count().saturating_sub(lines);
        let Some(line) = self.highlighted else {
            return 0;
        };
        if self.available().last() == Some(line) {
            return most.min(line);
        }
        line.saturating_add(1).saturating_sub(lines)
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
        let lines = self.options().enumerate();
        lines.filter_map(|(line, option)| option.is_available.then_some(line))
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
