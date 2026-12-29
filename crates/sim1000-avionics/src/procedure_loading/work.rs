// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the knob and the keys do on the page.

use avionics_base::navdata::{PointKind, ProcedureKind};

use super::minimum::Set;
use super::open::Loading;
use super::{Cursor, Item, Over, Selection, Sequence, Trouble};
use crate::around::Around;
use crate::key_window::Goes;
use crate::unit::Act;
use crate::user_page::Entry;
use crate::waypoint::{Field, Search};

/// The boxes in the order in which the crew goes through them: 02177-03b#s5-6.
const fn boxes(kind: ProcedureKind) -> &'static [Cursor] {
    match kind {
        ProcedureKind::Departure => &[
            Cursor::Airport,
            Cursor::Title,
            Cursor::Runway,
            Cursor::Transition,
            Cursor::Sequence,
            Cursor::Load,
        ],
        ProcedureKind::Arrival => &[
            Cursor::Airport,
            Cursor::Title,
            Cursor::Transition,
            Cursor::Runway,
            Cursor::Sequence,
            Cursor::Load,
        ],
        ProcedureKind::Approach => &[
            Cursor::Airport,
            Cursor::Title,
            Cursor::Transition,
            Cursor::Minimum,
            Cursor::MinimumFeet,
            Cursor::MinimumCelsius,
            Cursor::Sequence,
            Cursor::Load,
            Cursor::Activate,
        ],
    }
}

impl Loading {
    /// Does what this hand does on the page. Another one than those of the knob for the pages and of the keys beside
    /// it does nothing here.
    pub(crate) fn work(&mut self, act: Act, around: &mut Around<'_>) -> Goes {
        match act {
            Act::LargeFms(clicks) => self.large(clicks, around),
            Act::SmallFms(clicks) => self.small(clicks, around),
            Act::Enter => return self.enter(around),
            Act::Clear if !self.clear() => return Goes::Back,
            // The list closes: 02177-03b#s5-6-loading-an-approach-into-the-active-flight-plan-using-the. That what it had
            // highlighted stays chosen is assumed.
            Act::PushFms => (self.list, self.has_menu) = (None, false),
            // The guide has a menu for an approach alone, which is loaded into the plan that is flown. What stands over
            // the page goes, which is assumed, as with a direct course.
            Act::Menu if self.kind == ProcedureKind::Approach && around.is_flown() => {
                (self.over, self.list) = (None, None);
                self.has_menu = true;
            }
            _ => {}
        }
        Goes::On
    }

    /// Whether the cursor can stand there now.
    fn has(&self, cursor: Cursor, around: &Around<'_>) -> bool {
        let is_chosen = self.selection.is_some();
        let is_flown = is_chosen && around.is_flown() && !self.is_viewed;
        let minimum = || self.minimum((around.minimum, around.minimum_of));
        match cursor {
            Cursor::Airport => true,
            Cursor::Title => self.airport.is_some(),
            Cursor::Runway | Cursor::Transition => is_chosen,
            Cursor::Sequence => is_chosen,
            Cursor::Load => is_chosen && !self.is_viewed,
            // Into a stored plan an approach is only loaded: PRC-083.
            Cursor::Minimum | Cursor::Activate => is_flown,
            Cursor::MinimumFeet => is_flown && minimum().is_on(),
            Cursor::MinimumCelsius => is_flown && minimum().is_compensated(),
        }
    }

    /// The next box, or the one before.
    fn beside(&self, is_next: bool, around: &Around<'_>) -> Option<Cursor> {
        let all = boxes(self.kind);
        let place = all.iter().position(|one| *one == self.cursor)?;
        let is_there = |one: &&Cursor| self.has(**one, around);
        if is_next {
            let behind = all.iter().skip(place.saturating_add(1));
            behind.copied().find(|one| is_there(&one))
        } else {
            let before = all.iter().take(place).rev();
            before.copied().find(|one| is_there(&one))
        }
    }

    /// Turns the large ring: to another letter, line or box, and not beyond the first and the last.
    fn large(&mut self, clicks: i8, around: &Around<'_>) {
        if self.highlight(clicks, around) {
            return;
        }
        for _ in 0..clicks.unsigned_abs() {
            let is_next = clicks > 0;
            if self.cursor == Cursor::Airport {
                if !is_next {
                    self.search.go_back();
                    continue;
                }
                if self.search.go_on(self.airport.as_ref()) {
                    continue;
                }
            }
            if let Some(to) = self.beside(is_next, around) {
                if to == Cursor::Airport {
                    self.search.go_to_last();
                }
                self.cursor = to;
            }
        }
    }

    /// Turns the small ring: it chooses the letter, the line or the value at the cursor, and opens a list.
    fn small(&mut self, clicks: i8, around: &Around<'_>) {
        if clicks == 0 || self.highlight(clicks, around) {
            return;
        }
        match self.cursor {
            Cursor::Airport => self.enter_letter(clicks, around),
            Cursor::Title | Cursor::Runway | Cursor::Transition => {
                if let Err(trouble) = self.open_list(self.cursor, around) {
                    self.refuse(trouble);
                }
            }
            Cursor::Minimum | Cursor::MinimumFeet | Cursor::MinimumCelsius => {
                self.turn_minimum(self.cursor, clicks, around);
            }
            Cursor::Sequence => self.scroll(clicks, around),
            Cursor::Load | Cursor::Activate => {}
        }
    }

    /// Goes to another leg. While the database cannot be read, or has others than those that are shown, only those in
    /// sight are there.
    fn scroll(&mut self, clicks: i8, around: &Around<'_>) {
        let (to, above) = self.sequence.turned(clicks, self.kind);
        if above != self.sequence.above {
            let own = self.selection.ok_or(Trouble::Changed);
            let Ok(whole) = own.and_then(|own| self.look(&own, above, around)) else {
                return;
            };
            if !whole.sequence.is_of(&self.sequence) {
                return;
            }
            self.sequence = whole.sequence;
        }
        self.sequence.selected = to;
    }

    /// Highlights another line of an open list, or the other answer. False: there is neither.
    fn highlight(&mut self, clicks: i8, around: &Around<'_>) -> bool {
        match &mut self.over {
            Some(Over::Monitoring { is_yes, .. } | Over::Obstacles { is_yes, .. }) => {
                if clicks != 0 {
                    *is_yes = clicks < 0;
                }
                return true;
            }
            Some(Over::Trouble(_)) => return true,
            // The menu has one option.
            None if self.has_menu => return true,
            None => {}
        }
        let Some(shown) = self.list else {
            return false;
        };
        // While the database cannot be read the list stays as it was, and so does what is highlighted.
        if let Ok(items) = self.items(self.cursor, around) {
            let to = shown.selected.saturating_add_signed(clicks.into());
            let seen = items.seen(to, shown.above);
            self.list = Some(seen);
            if let Some(item) = seen.chosen() {
                self.choose(item, around);
            }
        }
        true
    }

    /// The first click opens an empty entry, as in the flight plan. Another airport has other procedures.
    fn enter_letter(&mut self, clicks: i8, around: &Around<'_>) {
        let mut left = clicks;
        if self.search.is_whole() && self.search.field == Field::Ident {
            self.search = Search::of(Entry::of(None));
            left = clicks.saturating_sub(1);
        }
        let index = around.index().of(PointKind::Airport);
        self.airport = self.search.turn(left, index);
        self.forget();
    }

    /// Nothing is chosen any more.
    pub(super) fn forget(&mut self) {
        (self.selection, self.sequence) = (None, Sequence::default());
        (self.frequency, self.fault, self.list) = (None, None, None);
        self.set = Set::default();
    }

    /// Opens the list of a box with what is chosen there already, or the first of it. One without a choice does not
    /// open, and that one is taken. True: it is open.
    pub(super) fn open_list(
        &mut self,
        cursor: Cursor,
        around: &Around<'_>,
    ) -> Result<bool, Trouble> {
        let items = self.items(cursor, around)?;
        let place = items.place_of(self.selection.as_ref());
        let seen = items.seen(place, 0);
        let item = seen.chosen().ok_or(Trouble::Changed)?;
        let is_kept = |own: Selection| item.is_of(&own);
        if !self.selection.is_some_and(is_kept) {
            self.choose(item, around);
        }
        let is_open = seen.all > 1;
        self.list = is_open.then_some(seen);
        Ok(is_open)
    }

    /// Goes on to the next box in which there is something to choose. Where something can be loaded it passes over the
    /// legs: 02177-03b#s5-6-loading-a-departure-into-the-active-flight-plan-using-the.
    pub(super) fn go_on(&mut self, around: &Around<'_>) {
        for _ in boxes(self.kind) {
            let Some(next) = self.beside(true, around) else {
                return;
            };
            if next == Cursor::Sequence && !self.is_viewed {
                self.cursor = next;
                continue;
            }
            let has_list = matches!(next, Cursor::Title | Cursor::Runway | Cursor::Transition);
            if !has_list {
                self.cursor = next;
                return;
            }
            match self.open_list(next, around) {
                Ok(is_open) => {
                    self.cursor = next;
                    if is_open {
                        return;
                    }
                }
                Err(trouble) => {
                    self.refuse(trouble);
                    return;
                }
            }
        }
    }

    /// Says why there is no list. That the airport has nothing of the kind stands in the box itself.
    pub(super) fn refuse(&mut self, trouble: Trouble) {
        if trouble == Trouble::NoneThere {
            self.forget();
            self.fault = Some(trouble);
        } else {
            self.over = Some(Over::Trouble(trouble));
        }
    }

    /// Takes back: what stands over the page closes, then the menu or the list, and otherwise the page. False: that.
    fn clear(&mut self) -> bool {
        self.over.take().is_some()
            || core::mem::take(&mut self.has_menu)
            || self.list.take().is_some()
    }
}

impl Item {
    /// Whether it is chosen already.
    fn is_of(&self, own: &Selection) -> bool {
        match self {
            Self::Title(titled) => *titled == own.titled,
            Self::Runway(runway) => *runway == own.runway,
            Self::Transition(transition) => *transition == own.transition,
        }
    }
}
