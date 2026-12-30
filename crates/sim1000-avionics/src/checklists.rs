// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The checklists of the aircraft: groups of lists, and what is to be done in each.
//!
//! They come with the aircraft. A host reads them once and lends them to every step, and the crew cannot change them:
//! requirement ADD-254.

use core::ops::Range;

use avionics_base::memory::{List, Name};

mod read;

/// So many groups fit.
pub const GROUPS: usize = 8;
/// So many lists fit, in all groups together.
pub const LISTS: usize = 64;
/// So many items fit, in all lists together.
pub const ITEMS: usize = 512;

/// So many letters the name of a group or of a list has at most.
pub const TITLE: usize = 32;
/// So many has what an item is about. With its response it fits on a line.
pub const WHAT: usize = 40;
/// So many has the response.
pub const RESPONSE: usize = 26;
/// So many bytes there are for each letter. Latin, Greek and Cyrillic ones hardly ever need more, and a page with
/// room for every script would make the deck larger for lists that hardly anybody has.
const BYTES: usize = 2;

/// The name of a group or of a list.
pub type Title = Name<{ TITLE * BYTES }>;
/// What an item is about.
pub type What = Name<{ WHAT * BYTES }>;
/// What is to be done with that, or how it has to be.
pub type Response = Name<{ RESPONSE * BYTES }>;

/// Some lists that belong together.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Group {
    /// Its name.
    pub name: Title,
    /// It has the lists for an emergency.
    pub is_emergency: bool,
    /// The place of its first list. Those of the next group follow behind its last one.
    begins: usize,
}

/// One checklist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Checklist {
    /// Its name.
    pub name: Title,
    /// The place of its first item.
    begins: usize,
}

/// One line of a checklist.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Item {
    /// What it is about.
    pub what: What,
    /// What is to be done with that. It can be empty.
    pub response: Response,
}

/// All of them. Every group has a list, every list has an item, and at most one group is for an emergency.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checklists {
    /// The name of the file that they are from.
    file: Title,
    groups: List<Group, GROUPS>,
    lists: List<Checklist, LISTS>,
    items: List<Item, ITEMS>,
}

/// Why a file has no checklists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ChecklistsError {
    /// There is no group in it.
    #[error("there is nothing in it")]
    Nothing,
    /// A line that cannot be used.
    #[error("line {line}: {wrong}")]
    Line {
        /// Which, from 1.
        line: usize,
        /// Why.
        wrong: Wrong,
    },
}

/// What is wrong with a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Wrong {
    /// A group, a list or an item without a name.
    #[error("the name is missing")]
    NoName,
    /// A group without its second bracket.
    #[error("the bracket is not closed")]
    Open,
    /// More letters than fit on the screen.
    #[error("there is room for {most} letters")]
    TooLong {
        /// So many fit.
        most: usize,
    },
    /// Few enough letters, but of a script that needs more bytes for each than there are.
    #[error("these letters need more than the {most} bytes that there are for them")]
    TooWide {
        /// So many bytes fit.
        most: usize,
    },
    /// Letters that nobody can see.
    #[error("there is a letter that cannot be shown")]
    Unseen,
    /// An item with a third part.
    #[error("an item has two parts")]
    ThirdPart,
    /// A list before the first group.
    #[error("a list needs a group before it")]
    NoGroup,
    /// An item before the first list of its group.
    #[error("an item needs a list before it")]
    NoList,
    /// A group that has no list.
    #[error("the group has no list")]
    EmptyGroup,
    /// A list that has no item.
    #[error("the list has no item")]
    EmptyList,
    /// A second group for an emergency.
    #[error("there is a group for an emergency already")]
    SecondEmergency,
    /// There are too many groups, lists or items.
    #[error("there is room for {most} of these")]
    TooMany {
        /// So many fit.
        most: usize,
    },
}

impl Checklists {
    /// Those that a `text` has. One that is wrong in any place has none: half of a checklist looks like a whole one.
    ///
    /// Every line stands for itself: `[Name]` begins a group and `[!Name]` the one for an emergency, `= Name` begins a
    /// list, and any other line is an item, `what | response`. A line that begins with `#` is a remark.
    ///
    /// # Errors
    ///
    /// The first line that cannot be used, and why.
    pub fn read(text: &str) -> Result<Self, ChecklistsError> {
        read::read(text)
    }

    /// The same with the name of the `file` that they are from, or as much of it as there is room for.
    #[must_use]
    pub fn from_file(mut self, file: &str) -> Self {
        let ends = file.char_indices().map(|(at, _)| at).nth(TITLE);
        let file = ends.and_then(|end| file.get(..end)).unwrap_or(file);
        self.file = Title::new(file).unwrap_or_default();
        self
    }

    /// The name of the file that they are from. Empty: nobody has told it.
    #[must_use]
    pub fn file(&self) -> &str {
        &self.file
    }

    /// The groups in their order.
    #[must_use]
    pub fn groups(&self) -> &[Group] {
        self.groups.items()
    }

    /// The lists of all groups in their order.
    #[must_use]
    pub fn lists(&self) -> &[Checklist] {
        self.lists.items()
    }

    /// The places of the lists of a group.
    #[must_use]
    pub fn lists_of(&self, group: usize) -> Range<usize> {
        let begins = |at: usize| self.groups.items().get(at).map(|group| group.begins);
        let all = self.lists.len();
        let next = begins(group.saturating_add(1)).unwrap_or(all);
        begins(group).unwrap_or(all)..next
    }

    /// The place of the group that has this list.
    #[must_use]
    pub fn group_of(&self, list: usize) -> Option<usize> {
        let groups = self.groups.items();
        groups.iter().rposition(|group| group.begins <= list)
    }

    /// Whether this list is for an emergency.
    #[must_use]
    pub fn is_emergency(&self, list: usize) -> bool {
        let group = self.group_of(list);
        let group = group.and_then(|at| self.groups.items().get(at));
        group.is_some_and(|group| group.is_emergency)
    }

    /// The first list for an emergency.
    #[must_use]
    pub fn emergency(&self) -> Option<usize> {
        let mut groups = self.groups.items().iter();
        Some(groups.find(|group| group.is_emergency)?.begins)
    }

    /// The places of the items of a list, among those of all lists.
    #[must_use]
    pub fn items_of(&self, list: usize) -> Range<usize> {
        let begins = |at: usize| self.lists.items().get(at).map(|list| list.begins);
        let all = self.items.len();
        let next = begins(list.saturating_add(1)).unwrap_or(all);
        begins(list).unwrap_or(all)..next
    }

    /// The item at this place among those of all lists.
    #[must_use]
    pub fn item(&self, place: usize) -> Option<&Item> {
        self.items.items().get(place)
    }

    /// The list that comes after this one: the next of its group, and behind the last of that the first of the next
    /// group. Nothing leads into the group for an emergency or out of it.
    #[must_use]
    pub fn next(&self, list: usize) -> Option<usize> {
        let next = list
            .checked_add(1)
            .filter(|next| *next < self.lists.len())?;
        if self.group_of(next) == self.group_of(list) {
            return Some(next);
        }
        if self.is_emergency(list) {
            return None;
        }
        let behind = next..self.lists.len();
        behind.into_iter().find(|next| !self.is_emergency(*next))
    }
}

#[cfg(test)]
pub(crate) mod tests;
