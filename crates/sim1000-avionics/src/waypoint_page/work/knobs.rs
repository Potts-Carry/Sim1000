// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the two rings of the knob do on the pages.

use avionics_base::navdata::NavDb;

use super::super::{Cursor, LINES};
use super::{Entered, Work, WorkCursor};
use crate::flight_plan::FlightPlan;
use crate::user_page::Entry;
use crate::waypoint::{Field, Index, Search};

impl WorkCursor {
    /// Goes to the next letter or field of the waypoint. False: this is the last.
    fn go_on(&mut self, last: Field) -> bool {
        if let Some(entered) = &mut self.entered {
            let mut next = entered.search;
            let is_there = next.go_on(entered.found.as_ref()) && next.field <= last;
            if is_there {
                entered.search = next;
            }
            return is_there;
        }
        let next = match self.field {
            Field::Ident => Field::Facility,
            Field::Facility | Field::City => Field::City,
        };
        let is_there = self.field < last;
        if is_there {
            self.field = next;
        }
        is_there
    }

    fn go_back(&mut self) {
        if let Some(entered) = &mut self.entered {
            entered.search.go_back();
            return;
        }
        self.field = match self.field {
            Field::Ident | Field::Facility => Field::Ident,
            Field::City => Field::Facility,
        };
    }
}

impl Work {
    /// Turns the large ring: to another letter, another field or another frequency, and not beyond the first
    /// and the last. Among several waypoints it highlights another one.
    pub(crate) fn large(&mut self, clicks: i8, index: Index<'_>) {
        if self.turn_above(clicks, index) {
            return;
        }
        for _ in 0..clicks.unsigned_abs() {
            if clicks > 0 {
                self.go_on();
            } else {
                self.go_back();
            }
        }
    }

    fn go_on(&mut self) {
        let (Some(open), Some(cursor)) = (&self.open, &mut self.cursor) else {
            return;
        };
        if cursor.at == Cursor::Waypoint && cursor.go_on(open.sort.last()) {
            return;
        }
        let next = match cursor.at {
            Cursor::Waypoint => [Cursor::Runway, Cursor::Frequency(0)],
            Cursor::Runway => [Cursor::Lights, Cursor::Frequency(0)],
            Cursor::Lights => [Cursor::Frequency(0); 2],
            Cursor::Frequency(place) => [Cursor::Frequency(place.saturating_add(1)); 2],
        };
        if let Some(at) = next.into_iter().find(|at| open.has(*at)) {
            cursor.at = at;
            // Whoever goes on below the waypoint gives up what is being entered. Basis: assumed.
            cursor.entered = None;
        }
        self.scroll();
    }

    fn go_back(&mut self) {
        let (Some(open), Some(cursor)) = (&self.open, &mut self.cursor) else {
            return;
        };
        let before = match cursor.at {
            Cursor::Waypoint => {
                cursor.go_back();
                return;
            }
            Cursor::Frequency(0) => [Cursor::Lights, Cursor::Runway],
            Cursor::Frequency(place) => [Cursor::Frequency(place.saturating_sub(1)); 2],
            Cursor::Lights => [Cursor::Runway; 2],
            Cursor::Runway => [Cursor::Waypoint; 2],
        };
        let at = before.into_iter().find(|at| open.has(*at));
        cursor.at = at.unwrap_or_default();
        if cursor.at == Cursor::Waypoint {
            cursor.field = open.sort.last();
        }
        self.scroll();
    }

    /// The line of the cursor is always among those shown.
    fn scroll(&mut self) {
        if let Some(Cursor::Frequency(place)) = self.cursor.map(|cursor| cursor.at) {
            let lowest = place.saturating_add(1).saturating_sub(LINES);
            self.part.above = self.part.above.clamp(lowest, place);
        }
    }

    /// Turns the small ring: it chooses the letter at the cursor, or another runway.
    pub(crate) fn small(
        &mut self,
        clicks: i8,
        index: Index<'_>,
        plan: &FlightPlan,
        database: &dyn NavDb,
    ) {
        if clicks == 0 || self.turn_above(clicks, index) {
            return;
        }
        let shown = self.chosen(plan, database);
        let (Some(open), Some(cursor)) = (&self.open, &mut self.cursor) else {
            return;
        };
        match cursor.at {
            Cursor::Waypoint => {
                // An entry begins with the first letter of what is shown, as on the page with the waypoints of
                // the crew. Basis: assumed.
                let begun = cursor.entered.map(|entered| entered.search);
                let mut search = begun.unwrap_or_else(|| {
                    let ident = Entry::of(shown.map(|shown| shown.ident));
                    Search::of(ident).in_field(cursor.field)
                });
                let found = search.turn(clicks, index.of(open.sort.kind()));
                cursor.entered = Some(Entered { search, found });
            }
            Cursor::Runway => {
                let last = open.runway().map(|runway| runway.all.saturating_sub(1));
                let to = self.part.runway.saturating_add_signed(isize::from(clicks));
                self.part.runway = to.min(last.unwrap_or_default());
            }
            Cursor::Lights | Cursor::Frequency(_) => {}
        }
    }

    /// Turns in what stands over the page. False: there is nothing.
    fn turn_above(&mut self, clicks: i8, index: Index<'_>) -> bool {
        if self.is_unreadable {
            return true;
        }
        let (Some(all), Some(open)) = (&mut self.duplicates, &self.open) else {
            return false;
        };
        *all = index
            .of(open.sort.kind())
            .turned(all, clicks)
            .unwrap_or(*all);
        true
    }
}
