// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page with the waypoints that the crew has made: what is chosen and entered there.

use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_base::readings::{Degrees, Readings, UnitKind};
use avionics_base::time::Time;
use avionics_plan::Here;

pub use entry::Entry;
pub use fields::Field;
pub use form::Form;
pub(crate) use offers::{Offer, is_on_ground};

use crate::around::Around;
use crate::dead_reckoning::Placed;
use crate::plan_comment::CommentEntry;
use crate::plan_work::PlanWindow;
use crate::setup::{PositionFormat, Storage};
use crate::setup_page::NumberEntry;
use crate::unit::told;
use crate::user_points::{UserPoint, UserPoints};

mod comment;
mod confirmed;
mod degrees;
mod entry;
mod fields;
mod form;
mod offers;
mod placing;
mod seek;

use confirmed::Naming;
use placing::Changing;

/// How many lines of the list the page shows.
pub const LINES: usize = 9;

/// What the page asks. The answer that is highlighted is yes at first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Question {
    /// Whether to make a waypoint of this name.
    Make(Ident),
    /// Whether to give this one another name.
    Rename {
        /// The name that it has.
        from: Ident,
        /// The new one.
        to: Ident,
    },
    /// Whether to delete it.
    Delete(Ident),
    /// Whether to delete all of them.
    DeleteAll,
}

/// Why a waypoint was not made or not changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UserFault {
    /// All 1,000 user waypoint places are already taken.
    Full,
    /// A user waypoint with that identifier already exists.
    Exists,
    /// The database may have a waypoint with that identifier and cannot be read there.
    Unreadable,
    /// Its place cannot be told from itself.
    Itself,
    /// The two radials make no place.
    NoCrossing,
    /// Nobody knows where magnetic north is at the waypoint from which its place is told.
    NoVariation,
    /// It is in the active flight plan or flown to, which would not follow it.
    Flown,
    /// The active flight plan has one of that name at another place, or it is flown to.
    NameFlown,
    /// Nobody knows where the aircraft is, where a new one would be.
    NoPosition,
}

/// The cursor of the page, and what is done with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Cursor {
    /// Where it stands.
    pub field: Field,
    /// The name that is being entered.
    pub entry: Option<Entry>,
    /// The number that is being entered.
    pub number: Option<NumberEntry>,
    /// What is being written about the waypoint.
    pub comment: Option<CommentEntry>,
    /// It is in the dark half of its flashing.
    pub is_dark: bool,
}

/// What the page shows.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct UserPage {
    /// The waypoint that is chosen, or the one of the list on which the cursor stands.
    pub point: Option<UserPoint>,
    /// What the fields about its place have, while the crew changes that and otherwise.
    pub form: Option<Form>,
    /// The lines of the list.
    pub lines: [Option<UserPoint>; LINES],
    /// How many are above the first of them, and how many there are in all.
    pub above: usize,
    /// How many waypoints there are.
    pub all: usize,
    /// The crew has put the list away.
    pub is_list_hidden: bool,
    /// The cursor, while it is on.
    pub cursor: Option<Cursor>,
    /// What is asked, and whether yes is highlighted.
    pub question: Option<(Question, bool)>,
    /// What the window `Waypoint Setup` has in its field, while it is open, and whether the cursor there is in the dark
    /// half of its flashing.
    pub setup: Option<(Storage, bool)>,
    /// The window in which the crew looks for a waypoint from which the place is told.
    pub window: Option<PlanWindow>,
    /// Notice shown when a waypoint was not made or not changed.
    pub fault: Option<UserFault>,
}

/// Where the first satellite receiver has the aircraft.
pub(crate) fn here(readings: &Readings<'_>, now: Time) -> Option<LatLon> {
    told(readings.position, UnitKind::SatelliteReceiver, 1, now).place()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WorkField {
    /// In a box above the list.
    At(Field),
    Listed(Ident),
}

impl Default for WorkField {
    fn default() -> Self {
        Self::At(Field::Name)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct WorkCursor {
    field: WorkField,
    entry: Option<Entry>,
    /// For what the name is entered.
    naming: Naming,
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
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Work {
    chosen: Option<Ident>,
    cursor: Option<WorkCursor>,
    question: Option<(Question, bool)>,
    fault: Option<UserFault>,
    /// What is chosen in the window `Waypoint Setup`, while it is open.
    storage: Option<Storage>,
    /// It stays so on other pages too, until the power goes. Basis: assumed.
    is_list_hidden: bool,
    /// What is being written about the chosen one.
    comment: Option<CommentEntry>,
    /// The fields about the place, while they have another one than the waypoint.
    changing: Option<Changing>,
}

impl Work {
    /// The page was left: the cursor, question, and any notice go with it.
    pub(crate) const fn leave(&mut self) {
        self.cursor = None;
        self.question = None;
        self.fault = None;
        self.storage = None;
        self.comment = None;
        self.changing = None;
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
        self.cursor.is_some()
            || self.question.is_some()
            || self.fault.is_some()
            || self.storage.is_some()
    }

    /// Pushes the knob: the cursor comes, or goes with whatever was not confirmed.
    pub(crate) fn push(&mut self) {
        let had = self.has_cursor();
        self.leave();
        self.cursor = (!had).then(WorkCursor::default);
    }

    fn resolve_field(field: WorkField, points: &UserPoints) -> Field {
        match field {
            WorkField::At(field) => field,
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

    /// The fields have what the waypoint has again, perhaps without the one of the cursor. That goes to the kind of the
    /// reference then, which is always there. Basis: assumed.
    pub(crate) fn stand(&mut self, points: &UserPoints) {
        let kind = self.form(points).map(|form| form.kind);
        let Some((WorkField::At(field), kind)) = self.cursor.map(|cursor| cursor.field).zip(kind)
        else {
            return;
        };
        let mut fields = Field::above_the_list(Some(kind));
        if fields.all(|one| one != field) {
            self.go_on(Field::Kind);
        }
    }

    /// Puts the cursor on this field above the list.
    const fn go_on(&mut self, to: Field) {
        if let Some(cursor) = &mut self.cursor {
            cursor.field = WorkField::At(to);
        }
    }

    /// Turns the large ring: to another letter or figure of an entry, and otherwise to another field. Those of the
    /// list come last, one after the other.
    pub(crate) fn large(&mut self, clicks: i8, around: &Around<'_>) {
        if self.fault.is_some()
            || self.storage.is_some()
            || self.answer(clicks)
            || self.large_in_place(clicks, around)
            || self.large_in_comment(clicks, around.points)
        {
            return;
        }
        let kind = self.form(around.points).map(|form| form.kind);
        let Some(cursor) = &mut self.cursor else {
            return;
        };
        if let Some(entry) = &mut cursor.entry {
            entry.go(clicks);
            return;
        }
        let (all, above) = (around.points.all(), Field::above_the_list(kind));
        let high = above.clone().count();
        let place = match Self::resolve_field(cursor.field, around.points) {
            Field::Listed(place) => place.saturating_add(high),
            field => above.clone().position(|one| one == field).unwrap_or(0),
        };
        let listed = if self.is_list_hidden { 0 } else { all.len() };
        let last = listed.saturating_add(high).saturating_sub(1);
        let to = place.saturating_add_signed(clicks.into()).min(last);
        cursor.field = match to.checked_sub(high).and_then(|place| all.get(place)) {
            Some(point) => WorkField::Listed(point.ident),
            None => WorkField::At(above.clone().nth(to).unwrap_or_default()),
        };
        // What is entered of a place and gives none belongs to the fields that the cursor leaves.
        // The comment lies between them.
        let is_among = |field: Field| field.is_of_the_reference() || field == Field::Comment;
        if !matches!(cursor.field, WorkField::At(field) if is_among(field)) {
            self.changing = None;
        }
    }

    /// Turns the small ring: it chooses the letter or the figure at the cursor. The entry of a name begins with the
    /// first letter of the chosen one. Basis of that: assumed.
    pub(crate) fn small(&mut self, clicks: i8, around: &Around<'_>, format: PositionFormat) {
        if clicks == 0
            || self.fault.is_some()
            || self.choose_storage(clicks)
            || self.answer(clicks)
            || self.small_in_place(clicks, around, format)
            || self.small_in_comment(clicks, around.points)
        {
            return;
        }
        let first = Entry::of(self.chosen);
        if let Some(cursor) = &mut self.cursor
            && cursor.field == WorkField::At(Field::Name)
        {
            if cursor.entry.is_none() {
                cursor.naming = Naming::Choose;
            }
            cursor.entry.get_or_insert(first).turn(clicks);
        }
    }

    /// Chooses how long a new waypoint is kept: to the right it goes with the power. False: the window is not open.
    fn choose_storage(&mut self, clicks: i8) -> bool {
        let Some(storage) = &mut self.storage else {
            return false;
        };
        *storage = if clicks > 0 {
            Storage::Temporary
        } else {
            Storage::Normal
        };
        true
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

    /// Takes back: a notice, question or what is entered goes. Otherwise it asks whether to delete the waypoint.
    pub(crate) fn clear(&mut self, points: &UserPoints) {
        if self.fault.take().is_some()
            || self.question.take().is_some()
            || self.storage.take().is_some()
            || self.comment.take().is_some()
            || self.clear_in_place(points)
        {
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
    /// The aircraft is where `ground` has it, and the north of the display lies so far to the east of true north there.
    pub(crate) fn page(
        &self,
        points: &UserPoints,
        ground: Placed<(Here, Option<Degrees>)>,
        is_dark: bool,
    ) -> UserPage {
        let all = points.all();
        let cursor = self.cursor.map(|cursor| Cursor {
            field: Self::resolve_field(cursor.field, points),
            entry: cursor.entry,
            number: self.number(points),
            comment: self.comment.filter(|_| self.commented(points).is_some()),
            is_dark,
        });
        let is_listed = matches!(cursor, Some(cursor) if matches!(cursor.field, Field::Listed(_)));
        let point = self.point(points);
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
            point: point.copied(),
            form: if is_listed {
                point.map(Form::of)
            } else {
                self.form(points)
            },
            lines,
            above,
            all: all.len(),
            is_list_hidden: self.is_list_hidden,
            cursor,
            question: self.question,
            setup: self.storage.map(|storage| (storage, is_dark)),
            window: self.window(points, ground, is_dark),
            fault: self.fault,
        }
    }
}

#[cfg(test)]
mod tests;
