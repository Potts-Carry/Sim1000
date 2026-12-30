// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew does on the page with the checklists.

use core::ops::Range;

use super::{CHECKLIST, ChecklistPage, Choice, Choosing, Ending, LINES, Line, NAMES, Selected};
use crate::checklists::{Checklists, ITEMS};
use crate::softkeys::levels::{KeyState, Row};

/// The softkeys: 02177-03b#fig-8-64.
const GROUP: &str = "Group";
const LIST: &str = CHECKLIST;
const CHECK: &str = "Check";
/// What stands on the key before when the cursor is on an item that is done, and on the question at the end.
const UNCHECK: &str = "Uncheck";
const OPEN: &str = "Open";
const RETURN: &str = "Return";
pub(crate) const EXIT: &str = "Exit";
const EMERGENCY: &str = "EMER";

/// A list, and how far the crew is in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Place {
    list: usize,
    /// The place in the list. Behind the last item comes the question whether to go to the next one.
    at: usize,
}

/// What the crew is about to choose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Chosen {
    /// This group.
    Group(usize),
    /// This list, among those of its group.
    List(usize),
}

/// What the softkeys go by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Keys {
    /// What the cursor is on, if it is there: an item that has no mark, one that has, or the question at the end and
    /// whether anything follows.
    at: Option<At>,
    has_emergency: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum At {
    Item { is_checked: bool },
    End { has_next: bool },
}

/// How far the crew is with the checklists. The marks stay for as long as the display has power.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Work {
    place: Place,
    has_cursor: bool,
    choice: Option<Chosen>,
    /// Where the crew was before it went to those for an emergency.
    before: Option<Place>,
    /// The items that are done, by their place among those of all lists.
    marks: [bool; ITEMS],
    /// The item from which the key that takes back has just taken the mark.
    taken: Option<usize>,
    keys: Keys,
}

impl Default for Work {
    fn default() -> Self {
        Self {
            place: Place::default(),
            has_cursor: false,
            choice: None,
            before: None,
            marks: [false; ITEMS],
            taken: None,
            keys: Keys::default(),
        }
    }
}

impl Work {
    /// Leaves the page as the crew has left it, and only takes the cursor and the window away.
    pub(crate) const fn leave(&mut self) {
        self.has_cursor = false;
        self.choice = None;
    }

    /// Closes the window from which something is chosen.
    pub(crate) const fn drop_unconfirmed(&mut self) {
        self.choice = None;
    }

    /// Puts the cursor where it was.
    pub(crate) const fn take_cursor(&mut self) {
        self.has_cursor = true;
    }

    /// Whether the knob belongs to this page, and not to those of the display.
    pub(crate) const fn has_knob(&self) -> bool {
        self.has_cursor || self.choice.is_some()
    }

    /// Looks what the softkeys can do now.
    pub(crate) fn look(&mut self, all: &Checklists) {
        let items = all.items_of(self.place.list);
        let at = match items.clone().nth(self.place.at) {
            Some(item) => At::Item {
                is_checked: self.has_mark(item),
            },
            None => At::End {
                has_next: all.next(self.place.list).is_some(),
            },
        };
        self.keys = Keys {
            at: (self.has_cursor && self.choice.is_none()).then_some(at),
            has_emergency: all.emergency().is_some(),
        };
    }

    /// How a softkey of the page stands. None: it is none of these.
    pub(crate) fn state(&self, label: &str) -> Option<KeyState> {
        let can = match label {
            GROUP | LIST | EXIT => true,
            // Without the cursor there is nothing to check.
            CHECK => match self.keys.at {
                Some(At::Item { .. }) => true,
                Some(At::End { has_next }) => has_next,
                None => false,
            },
            RETURN => self.before.is_some(),
            EMERGENCY => self.keys.has_emergency,
            _ => return None,
        };
        Some(if can {
            KeyState::Ready
        } else {
            KeyState::Unavailable
        })
    }

    /// Names the softkey for an item by what it does now.
    pub(crate) fn name_key(&self, row: &mut Row) {
        let name = match self.keys.at {
            Some(At::Item { is_checked: true }) => UNCHECK,
            Some(At::End { .. }) => OPEN,
            _ => return,
        };
        for key in row.iter_mut().flatten().filter(|key| key.label == CHECK) {
            key.label = name;
        }
    }

    /// Presses one of them, which can be pressed.
    pub(crate) fn press(&mut self, label: &str, all: &Checklists) {
        let group = all.group_of(self.place.list).unwrap_or_default();
        match label {
            GROUP => self.choice = Some(Chosen::Group(group)),
            LIST => self.choice = Some(Chosen::List(self.place.list)),
            CHECK if self.keys.at == Some(At::Item { is_checked: true }) => self.uncheck(all),
            CHECK => self.enter(all),
            EMERGENCY => self.choice = all.emergency().map(Chosen::List),
            RETURN => {
                if let Some(before) = self.before.take() {
                    self.place = before;
                    self.choice = None;
                    self.has_cursor = true;
                }
            }
            _ => {}
        }
        self.look(all);
    }

    /// Turns either knob: through the names of a window, and else through the items.
    pub(crate) fn turn(&mut self, clicks: i8, all: &Checklists) {
        let groups = 0..all.groups().len();
        match &mut self.choice {
            Some(Chosen::Group(group)) => *group = moved(*group, clicks, groups),
            Some(Chosen::List(list)) => {
                let its = all.group_of(*list).unwrap_or_default();
                *list = moved(*list, clicks, all.lists_of(its));
            }
            None => {
                let end = all.items_of(self.place.list).len();
                self.place.at = moved(self.place.at, clicks, 0..end.saturating_add(1));
            }
        }
        self.look(all);
    }

    /// Confirms what is chosen, checks the item at the cursor, or goes to the next list.
    pub(crate) fn enter(&mut self, all: &Checklists) {
        match self.choice.take() {
            Some(Chosen::Group(group)) => {
                let lists = all.lists_of(group);
                let list = if lists.contains(&self.place.list) {
                    self.place.list
                } else {
                    lists.start
                };
                self.choice = Some(Chosen::List(list));
            }
            Some(Chosen::List(list)) => self.open(list, all),
            None => {
                let mut items = all.items_of(self.place.list);
                if let Some(item) = items.nth(self.place.at) {
                    self.mark(item, true);
                    self.place.at = self.place.at.saturating_add(1);
                } else if let Some(next) = all.next(self.place.list) {
                    self.open(next, all);
                }
            }
        }
        self.look(all);
    }

    /// Opens a list with its first item. One that was finished begins anew, and one that is half done stays as it is.
    /// Basis of both: assumed, requirement ADD-315. From those for an emergency a key leads back.
    fn open(&mut self, list: usize, all: &Checklists) {
        let items = all.items_of(list);
        if self.is_done(items.clone()) {
            items.for_each(|item| self.mark(item, false));
        }
        let was_emergency = all.is_emergency(self.place.list);
        if !all.is_emergency(list) {
            self.before = None;
        } else if !was_emergency {
            self.before = Some(self.place);
        }
        self.place = Place { list, at: 0 };
        self.has_cursor = true;
    }

    /// Pushes the knob: a window closes. In a list for an emergency it does what the key beside it does, and else the
    /// cursor comes or goes.
    pub(crate) fn push(&mut self, all: &Checklists) {
        if self.choice.take().is_some() {
            self.look(all);
        } else if self.has_cursor && all.is_emergency(self.place.list) {
            self.enter(all);
        } else {
            self.has_cursor = !self.has_cursor;
            self.look(all);
        }
    }

    /// Takes back: a window closes, or the mark at the cursor goes.
    pub(crate) fn clear(&mut self, all: &Checklists) {
        if self.choice.take().is_none() && self.has_cursor {
            let mut items = all.items_of(self.place.list);
            let item = items.nth(self.place.at);
            let taken = item.filter(|item| self.has_mark(*item));
            self.uncheck(all);
            self.taken = taken;
        }
        self.look(all);
    }

    /// The key was let go, so that the mark was meant.
    pub(crate) const fn let_go(&mut self) {
        self.taken = None;
    }

    /// The key was held for the navigation map, and not for the mark, which comes back.
    pub(crate) fn give_back(&mut self) {
        if let Some(item) = self.taken {
            self.mark(item, true);
        }
    }

    fn uncheck(&mut self, all: &Checklists) {
        if let Some(item) = all.items_of(self.place.list).nth(self.place.at) {
            self.mark(item, false);
        }
    }

    /// Whatever the crew does with a mark is newer than what the key has taken.
    fn mark(&mut self, item: usize, is_done: bool) {
        self.taken = None;
        if let Some(mark) = self.marks.get_mut(item) {
            *mark = is_done;
        }
    }

    fn has_mark(&self, item: usize) -> bool {
        self.marks.get(item) == Some(&true)
    }

    /// Whether each of these items is done.
    fn is_done(&self, mut items: Range<usize>) -> bool {
        items.all(|item| self.has_mark(item))
    }

    /// The page, in the dark half of what flashes on the screen or in the other one.
    pub(crate) fn page(&self, all: &Checklists, is_dark: bool) -> Option<ChecklistPage> {
        let Place { list, at } = self.place;
        let items = all.items_of(list);
        // The question at the end has a line of its own, so the last items stay in sight.
        let above = above(at.min(items.len().saturating_sub(1)), LINES);
        let mut lines = [None; LINES];
        for (line, item) in lines.iter_mut().zip(items.clone().skip(above)) {
            *line = all.item(item).map(|its| Line {
                what: its.what,
                response: its.response,
                is_checked: self.has_mark(item),
            });
        }
        let is_end = at >= items.len();
        let is_done = self.is_done(items.clone());
        let ending = match (is_done, is_end) {
            (true, _) => Some(Ending::Finished),
            (false, true) => Some(Ending::NotFinished),
            (false, false) => None,
        };
        let selected = if is_end {
            Selected::Next
        } else {
            Selected::Line(at.saturating_sub(above))
        };
        // The head shows the group from which a list is being chosen.
        let head = match self.choice {
            Some(Chosen::List(chosen)) => chosen,
            _ => list,
        };
        let group = all.groups().get(all.group_of(head)?)?;
        // The frame around an item stays; the ground behind the question flashes as every cursor does.
        let is_lit = !is_end || !is_dark;
        let has_cursor = self.has_cursor && self.choice.is_none() && is_lit;
        Some(ChecklistPage {
            group: group.name,
            list: all.lists().get(list)?.name,
            lines,
            reach: [above, items.len()],
            selected: has_cursor.then_some(selected),
            ending,
            has_next: all.next(list).is_some(),
            choice: self.choice.map(|chosen| choice(chosen, all)),
        })
    }
}

/// The window from which something is chosen.
fn choice(chosen: Chosen, all: &Checklists) -> Choice {
    let mut names = [None; NAMES];
    let (of, at, reach) = match chosen {
        Chosen::Group(group) => {
            let above = above(group, NAMES);
            let in_sight = all.groups().iter().skip(above);
            for (name, group) in names.iter_mut().zip(in_sight) {
                *name = Some(group.name);
            }
            (Choosing::Group, group, [above, all.groups().len()])
        }
        Chosen::List(list) => {
            let lists = all.lists_of(all.group_of(list).unwrap_or_default());
            let at = list.saturating_sub(lists.start);
            let above = above(at, NAMES);
            let first = lists.start.saturating_add(above);
            let in_sight = all.lists().iter().take(lists.end).skip(first);
            for (name, list) in names.iter_mut().zip(in_sight) {
                *name = Some(list.name);
            }
            (Choosing::List, at, [above, lists.len()])
        }
    };
    let [above, _] = reach;
    Choice {
        of,
        names,
        chosen: at.saturating_sub(above),
        reach,
    }
}

/// So many are above those in sight, of which there are `most`, when the one at `place` is to be the last of them.
const fn above(place: usize, most: usize) -> usize {
    place.saturating_add(1).saturating_sub(most)
}

/// `clicks` from `place`, but not out of these places.
fn moved(place: usize, clicks: i8, places: Range<usize>) -> usize {
    let last = places.end.saturating_sub(1).max(places.start);
    place
        .saturating_add_signed(isize::from(clicks))
        .clamp(places.start, last)
}

#[cfg(test)]
mod tests;
