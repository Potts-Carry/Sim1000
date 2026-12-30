// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! How the checklists are read from the text of a file.

use avionics_base::memory::{List, Name};

use super::{
    Checklist, Checklists, ChecklistsError, GROUPS, Group, ITEMS, Item, LISTS, RESPONSE, TITLE,
    Title, WHAT, Wrong,
};

/// Where the second part of an item begins.
const PARTS: char = '|';

/// The checklists while they are read, with the lines of the last group and of the last list: only behind those it
/// shows whether they have anything.
struct Reading {
    all: Checklists,
    group: usize,
    list: usize,
}

pub(super) fn read(text: &str) -> Result<Checklists, ChecklistsError> {
    let mut reading = Reading {
        all: Checklists {
            file: Title::default(),
            groups: List::new(),
            lists: List::new(),
            items: List::new(),
        },
        group: 0,
        list: 0,
    };
    // Some editors begin a file with a mark that says how its letters are written.
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    for (place, words) in text.lines().enumerate() {
        let (line, words) = (place.saturating_add(1), words.trim());
        if words.is_empty() || words.starts_with('#') {
            continue;
        }
        let wrong = |wrong| ChecklistsError::Line { line, wrong };
        if let Some(group) = words.strip_prefix('[') {
            let name = group.strip_suffix(']').ok_or(wrong(Wrong::Open))?;
            reading.end_group()?;
            reading.group = line;
            reading.begin_group(name).map_err(wrong)?;
        } else if let Some(name) = words.strip_prefix('=') {
            reading.end_list()?;
            reading.list = line;
            reading.begin_list(name).map_err(wrong)?;
        } else {
            reading.add(words).map_err(wrong)?;
        }
    }
    if reading.all.groups.is_empty() {
        return Err(ChecklistsError::Nothing);
    }
    reading.end_group()?;
    Ok(reading.all)
}

impl Reading {
    /// Nothing more comes into the last group.
    fn end_group(&self) -> Result<(), ChecklistsError> {
        self.end_list()?;
        let lists = self.all.lists.len();
        let last = self.all.groups.items().last();
        if last.is_some_and(|group| group.begins == lists) {
            return Err(ChecklistsError::Line {
                line: self.group,
                wrong: Wrong::EmptyGroup,
            });
        }
        Ok(())
    }

    /// Nothing more comes into the last list.
    fn end_list(&self) -> Result<(), ChecklistsError> {
        let items = self.all.items.len();
        let last = self.all.lists.items().last();
        if last.is_some_and(|list| list.begins == items) {
            return Err(ChecklistsError::Line {
                line: self.list,
                wrong: Wrong::EmptyList,
            });
        }
        Ok(())
    }

    fn begin_group(&mut self, name: &str) -> Result<(), Wrong> {
        let name = name.trim();
        let marked = name.strip_prefix('!');
        if marked.is_some() && self.all.emergency().is_some() {
            return Err(Wrong::SecondEmergency);
        }
        let group = Group {
            name: named(marked.unwrap_or(name), TITLE)?,
            is_emergency: marked.is_some(),
            begins: self.all.lists.len(),
        };
        let pushed = self.all.groups.push(group);
        pushed.map_err(|_| Wrong::TooMany { most: GROUPS })
    }

    fn begin_list(&mut self, name: &str) -> Result<(), Wrong> {
        if self.all.groups.is_empty() {
            return Err(Wrong::NoGroup);
        }
        let list = Checklist {
            name: named(name, TITLE)?,
            begins: self.all.items.len(),
        };
        let pushed = self.all.lists.push(list);
        pushed.map_err(|_| Wrong::TooMany { most: LISTS })
    }

    fn add(&mut self, words: &str) -> Result<(), Wrong> {
        let group = self.all.groups.items().last();
        if group.is_none_or(|group| group.begins == self.all.lists.len()) {
            return Err(Wrong::NoList);
        }
        let (what, response) = words.split_once(PARTS).unwrap_or((words, ""));
        if response.contains(PARTS) {
            return Err(Wrong::ThirdPart);
        }
        let item = Item {
            what: named(what, WHAT)?,
            response: written(response, RESPONSE)?,
        };
        let pushed = self.all.items.push(item);
        pushed.map_err(|_| Wrong::TooMany { most: ITEMS })
    }
}

/// A name of at most so many letters, which is not empty.
fn named<const N: usize>(words: &str, most: usize) -> Result<Name<N>, Wrong> {
    let name = written(words, most)?;
    if name.as_str().is_empty() {
        return Err(Wrong::NoName);
    }
    Ok(name)
}

/// Words of at most so many letters, which all can be seen.
fn written<const N: usize>(words: &str, most: usize) -> Result<Name<N>, Wrong> {
    let words = words.trim();
    if words.contains(char::is_control) {
        return Err(Wrong::Unseen);
    }
    if words.chars().count() > most {
        return Err(Wrong::TooLong { most });
    }
    // Few enough, but some scripts need three or four bytes for each.
    Name::new(words).map_err(|_| Wrong::TooWide { most: N })
}
