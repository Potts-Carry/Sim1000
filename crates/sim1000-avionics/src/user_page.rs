// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page with the waypoints that the crew has made: what is chosen and entered there.
//!
//! Not here yet: the entry of a place and of a comment, another name for one that is there, the kinds of
//! reference that need a waypoint of a database, and the softkeys.

use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_base::readings::{Readings, UnitKind};
use avionics_base::time::Time;

pub(crate) use offers::is_on_ground;

use crate::unit::told;
use crate::user_points::{LETTERS, MakeError, UserPoint, UserPoints};

mod offers;

/// How many lines of the list the page shows.
pub const LINES: usize = 8;

const BLANK: u8 = b' ';
/// The order in which the small ring goes through the letters, round and round. Basis: assumed, as in the
/// other entries.
const ORDER: &[u8; 37] = b" ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";

/// Where the cursor stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Field {
    /// On the name.
    #[default]
    Name,
    /// On the field that says whether the waypoint is temporary.
    Temporary,
    /// On a waypoint of the list, counted from the first of all.
    Listed(usize),
}

/// What the page asks. The answer that is highlighted is yes at first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Question {
    /// Whether to make a waypoint of this name.
    Make(Ident),
    /// Whether to delete it.
    Delete(Ident),
    /// Whether to delete all of them.
    DeleteAll,
}

/// Why creating a user waypoint failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UserFault {
    /// All 1,000 user waypoint places are already taken.
    Full,
    /// A user waypoint with that identifier already exists.
    Exists,
}

/// The name that is being entered, blanks among its letters, and the one on which the cursor stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    /// The letters.
    pub letters: [u8; LETTERS],
    /// The place of the cursor, from zero.
    pub place: usize,
}

impl Entry {
    /// One that begins with this name.
    pub(crate) fn of(ident: Option<Ident>) -> Self {
        let mut letters = [BLANK; LETTERS];
        let name = ident.unwrap_or_default();
        for (letter, from) in letters.iter_mut().zip(name.as_str().bytes()) {
            *letter = from;
        }
        Self { letters, place: 0 }
    }

    /// Goes to another letter, and not beyond the first and the last. A blank ends the name, so it goes no
    /// further than to the next one of those.
    pub(crate) fn go(&mut self, clicks: i8) {
        let to = self.place.saturating_add_signed(isize::from(clicks));
        let behind = self.letters.iter().enumerate().skip(self.place);
        let blank = behind.clone().find(|(_, letter)| **letter == BLANK);
        let end = blank.map_or(LETTERS.saturating_sub(1), |(place, _)| place);
        self.place = to.min(end);
    }

    /// Chooses another letter at the cursor.
    pub(crate) fn turn(&mut self, clicks: i8) {
        let Some(letter) = self.letters.get_mut(self.place) else {
            return;
        };
        let from = ORDER.iter().position(|one| one == letter).unwrap_or(0);
        let to = (from as isize).saturating_add(isize::from(clicks));
        let to = to.rem_euclid(ORDER.len() as isize);
        *letter = ORDER.get(to as usize).copied().unwrap_or(BLANK);
    }

    /// The letters up to the cursor, without blanks.
    pub(crate) fn begun(&self) -> Ident {
        let mut begun = *self;
        for letter in begun.letters.iter_mut().skip(self.place.saturating_add(1)) {
            *letter = BLANK;
        }
        begun.ident()
    }

    /// Whether there is no letter at the cursor.
    pub(crate) fn has_ended(&self) -> bool {
        self.letters.get(self.place) == Some(&BLANK)
    }

    /// Fills in the letters behind the cursor with the rest of `ident`, which begins with those up to there.
    /// None: there are none.
    pub(crate) fn complete(&mut self, ident: Option<Ident>) {
        let begun = self.begun();
        let rest = ident.filter(|_| !self.has_ended()).unwrap_or_default();
        let mut rest = rest.as_str().bytes().skip(begun.len());
        for letter in self.letters.iter_mut().skip(self.place.saturating_add(1)) {
            *letter = rest.next().unwrap_or(BLANK);
        }
    }

    /// The name without its blanks.
    #[must_use]
    pub fn ident(&self) -> Ident {
        let mut joined = [BLANK; LETTERS];
        let letters = self.letters.iter().filter(|letter| **letter != BLANK);
        for (to, letter) in joined.iter_mut().zip(letters) {
            *to = *letter;
        }
        let name = core::str::from_utf8(&joined).unwrap_or_default();
        Ident::new(name.trim_end()).unwrap_or_default()
    }
}

/// The cursor of the page, and what is done with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Cursor {
    /// Where it stands.
    pub field: Field,
    /// The name that is being entered.
    pub entry: Option<Entry>,
    /// It is in the dark half of its flashing.
    pub is_dark: bool,
}

/// What the page shows.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct UserPage {
    /// The waypoint that is chosen, or the one of the list on which the cursor stands.
    pub point: Option<UserPoint>,
    /// The lines of the list.
    pub lines: [Option<UserPoint>; LINES],
    /// How many are above the first of them, and how many there are in all.
    pub above: usize,
    /// How many waypoints there are.
    pub all: usize,
    /// The cursor, while it is on.
    pub cursor: Option<Cursor>,
    /// What is asked, and whether yes is highlighted.
    pub question: Option<(Question, bool)>,
    /// Notice shown when creating a waypoint failed.
    pub fault: Option<UserFault>,
}

/// Where the first satellite receiver has the aircraft.
pub(crate) fn here(readings: &Readings<'_>, now: Time) -> Option<LatLon> {
    told(readings.position, UnitKind::SatelliteReceiver, 1, now).place()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum WorkField {
    #[default]
    Name,
    Temporary,
    Listed(Ident),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct WorkCursor {
    field: WorkField,
    entry: Option<Entry>,
    /// The entry was begun with the option for a new waypoint, of which nothing more is asked.
    is_new: bool,
}

fn resolve_listed(points: &UserPoints, ident: Ident) -> Option<usize> {
    let all = points.all();
    if all.is_empty() {
        return None;
    }
    Some(match points.place(ident) {
        Ok(idx) => idx,
        Err(idx) => idx.min(all.len().saturating_sub(1)),
    })
}

/// What the display remembers of its page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Work {
    chosen: Option<Ident>,
    cursor: Option<WorkCursor>,
    question: Option<(Question, bool)>,
    fault: Option<UserFault>,
}

impl Work {
    /// The page was left: the cursor, question, and any notice go with it.
    pub(crate) const fn leave(&mut self) {
        self.cursor = None;
        self.question = None;
        self.fault = None;
    }

    /// What is entered or asked and is not confirmed goes, and so does a notice, because something else opens
    /// over the page. The cursor stays. Basis: assumed.
    pub(crate) fn drop_unconfirmed(&mut self) {
        let cursor = self.cursor.map(|cursor| WorkCursor {
            entry: None,
            ..cursor
        });
        self.leave();
        self.cursor = cursor;
    }

    /// Whether the knobs belong to the page.
    pub(crate) const fn has_cursor(&self) -> bool {
        self.cursor.is_some() || self.question.is_some() || self.fault.is_some()
    }

    /// Pushes the knob: the cursor comes, or goes with whatever was not confirmed.
    pub(crate) fn push(&mut self) {
        let had = self.has_cursor();
        self.leave();
        self.cursor = (!had).then(WorkCursor::default);
    }

    fn resolve_field(field: WorkField, points: &UserPoints) -> Field {
        match field {
            WorkField::Name => Field::Name,
            WorkField::Temporary => Field::Temporary,
            WorkField::Listed(ident) => {
                resolve_listed(points, ident).map_or(Field::Temporary, Field::Listed)
            }
        }
    }

    /// The waypoint of the list on which the cursor stands, and otherwise the chosen one.
    pub(crate) fn point<'a>(&self, points: &'a UserPoints) -> Option<&'a UserPoint> {
        match self.cursor.map(|cursor| cursor.field) {
            Some(WorkField::Listed(ident)) => {
                resolve_listed(points, ident).and_then(|place| points.all().get(place))
            }
            _ => points.get(self.chosen?),
        }
    }

    /// Turns the large ring: to another letter of an entry, and otherwise to another field. Those of the
    /// list come last, one after the other.
    pub(crate) fn large(&mut self, clicks: i8, points: &UserPoints) {
        if self.fault.is_some() || self.answer(clicks) {
            return;
        }
        let Some(cursor) = &mut self.cursor else {
            return;
        };
        if let Some(entry) = &mut cursor.entry {
            entry.go(clicks);
            return;
        }
        let clicks = isize::from(clicks);
        let place = match Self::resolve_field(cursor.field, points) {
            Field::Name => 0,
            Field::Temporary => 1,
            Field::Listed(place) => place.saturating_add(2),
        };
        let all = points.all();
        let last = all.len().saturating_add(1);
        cursor.field = match place.saturating_add_signed(clicks).min(last) {
            0 => WorkField::Name,
            1 => WorkField::Temporary,
            place => all
                .get(place.saturating_sub(2))
                .map_or(WorkField::Temporary, |point| WorkField::Listed(point.ident)),
        };
    }

    /// Turns the small ring: it chooses the letter at the cursor. An entry begins with the first letter of
    /// the chosen name. Basis of that: assumed.
    pub(crate) fn small(&mut self, clicks: i8) {
        if clicks == 0 || self.fault.is_some() || self.answer(clicks) {
            return;
        }
        let first = Entry::of(self.chosen);
        if let Some(cursor) = &mut self.cursor
            && cursor.field == WorkField::Name
        {
            cursor.is_new &= cursor.entry.is_some();
            cursor.entry.get_or_insert(first).turn(clicks);
        }
    }

    /// Highlights the other answer. False: nothing is asked.
    fn answer(&mut self, clicks: i8) -> bool {
        let Some((_, is_yes)) = &mut self.question else {
            return false;
        };
        match clicks {
            0 => {}
            1.. => *is_yes = false,
            _ => *is_yes = true,
        }
        true
    }

    /// Confirms what is highlighted, with the aircraft `here`. A new waypoint is where the aircraft is; while
    /// that is not known none is made, which is assumed. All of them are deleted only while the aircraft
    /// `is_on_ground` still.
    pub(crate) fn enter(
        &mut self,
        points: &mut UserPoints,
        here: Option<LatLon>,
        is_on_ground: bool,
    ) {
        if self.fault.take().is_some() {
            return;
        }
        if let Some((question, is_yes)) = self.question.take() {
            if is_yes && (is_on_ground || question != Question::DeleteAll) {
                self.carry_out(question, points, here);
            }
            return;
        }
        let shown = self.point(points).map(|point| point.ident);
        let Some(cursor) = &mut self.cursor else {
            return;
        };
        match (cursor.field, cursor.entry.take()) {
            (WorkField::Name, Some(entry)) => {
                let ident = entry.ident();
                if points.get(ident).is_some() {
                    if cursor.is_new {
                        self.fault = Some(UserFault::Exists);
                    } else {
                        self.chosen = Some(ident);
                    }
                } else if !ident.is_empty() {
                    let question = Question::Make(ident);
                    if cursor.is_new {
                        self.carry_out(question, points, here);
                    } else {
                        self.question = Some((question, true));
                    }
                }
            }
            (WorkField::Name, None) => {}
            (WorkField::Temporary, _) => {
                if let Some(ident) = shown {
                    points.turn_temporary(ident);
                }
            }
            // The cursor goes back to the fields of the one that is chosen. Basis: assumed.
            (WorkField::Listed(_), _) => {
                self.chosen = shown;
                cursor.field = WorkField::Name;
            }
        }
    }

    fn carry_out(&mut self, question: Question, points: &mut UserPoints, here: Option<LatLon>) {
        match question {
            Question::Make(ident) => {
                if let Some(at) = here {
                    match points.try_make(ident, at) {
                        Ok(()) => self.chosen = Some(ident),
                        Err(MakeError::Full) => self.fault = Some(UserFault::Full),
                        Err(MakeError::Exists) => self.fault = Some(UserFault::Exists),
                        Err(MakeError::Invalid) => {}
                    }
                }
            }
            Question::Delete(ident) => {
                points.delete(ident);
                // The cursor may have stood on the last one.
                self.large(0, points);
            }
            Question::DeleteAll => {
                points.delete_all();
                self.large(0, points);
            }
        }
    }

    /// Takes back: a notice, question or what is entered goes. Otherwise it asks whether to delete the waypoint.
    pub(crate) fn clear(&mut self, points: &UserPoints) {
        if self.fault.take().is_some() || self.question.take().is_some() {
            return;
        }
        let point = self.point(points).map(|point| point.ident);
        if let Some(cursor) = &mut self.cursor
            && cursor.entry.take().is_none()
        {
            self.question = point.map(|ident| (Question::Delete(ident), true));
        }
    }

    /// What the page shows. The line of the cursor is always among those shown.
    pub(crate) fn page(&self, points: &UserPoints, is_dark: bool) -> UserPage {
        let all = points.all();
        let cursor = self.cursor.map(|cursor| Cursor {
            field: Self::resolve_field(cursor.field, points),
            entry: cursor.entry,
            is_dark,
        });
        let place = match cursor.map(|cursor| cursor.field) {
            Some(Field::Listed(place)) => place,
            _ => self
                .chosen
                .and_then(|chosen| points.place(chosen).ok())
                .unwrap_or_default(),
        };
        let above = place.saturating_add(1).saturating_sub(LINES);
        let mut lines = [None; LINES];
        for (line, point) in lines.iter_mut().zip(all.iter().skip(above)) {
            *line = Some(*point);
        }
        UserPage {
            point: self.point(points).copied(),
            lines,
            above,
            all: all.len(),
            cursor,
            question: self.question,
            fault: self.fault,
        }
    }
}

#[cfg(test)]
mod tests;
