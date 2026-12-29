// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The search for a waypoint in any of the three fields of its window: by its identifier, by the name of its
//! facility and by its city.
//!
//! How the rings go through the fields is derived from 02177-03b#s5-6: the large one selects the field, and the
//! small one begins to enter something there. That the large one goes on to the next field behind the last
//! letter, and with the first letter back to the one before, is assumed.

use core::cmp::Ordering;
use core::ops::ControlFlow;

use avionics_base::earth::LatLon;
use avionics_base::memory::{Ident, Name};
use avionics_base::navdata::{Airport, NavDbError, NavPoint, PlaceName, PointKind, StationFacts};

use super::{Found, Index, Waypoint, may_hide};
use crate::user_page::Entry;

/// So many letters of a name can be entered. Basis: assumed.
const MOST: usize = 24;
/// The order in which the small ring goes through the letters of a name, round and round. Basis: assumed.
const ORDER: &[u8; 44] = b" ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-/.&'()";

/// A field of the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Field {
    /// The identifier.
    #[default]
    Ident,
    /// The name of the facility.
    Facility,
    /// The city.
    City,
}

/// What the crew has entered to find a waypoint.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Search {
    /// The field with the cursor.
    pub field: Field,
    /// The identifier: that being entered, or that of the waypoint found by another field.
    pub ident: Entry,
    /// What is entered of the name of the facility or of the city, as far as the cursor. Empty: the cursor is
    /// on the whole field.
    pub words: Name<MOST>,
    /// The field that found the waypoint.
    by: Field,
    /// The cursor is on the identifier as a whole, of which no letter is being entered.
    is_whole: bool,
    /// How many have the name that was found, and which of them this is.
    alike: usize,
    chosen: usize,
    /// Where the aircraft was when that name was found. The nearest to it is the first of them, and they keep
    /// their places while the aircraft moves on.
    near: Option<LatLon>,
}

/// A waypoint found by the name of its facility or by its city.
struct Called {
    waypoint: Waypoint,
    /// How many have the same.
    alike: usize,
    chosen: usize,
}

impl Search {
    /// One for this identifier, with the cursor in it.
    #[must_use]
    pub const fn of(ident: Entry) -> Self {
        Self {
            field: Field::Ident,
            ident,
            words: Name::EMPTY,
            by: Field::Ident,
            is_whole: false,
            alike: 0,
            chosen: 0,
            near: None,
        }
    }

    /// One that shows this identifier, with the cursor on all of it.
    #[must_use]
    pub fn whole(ident: Option<Ident>) -> Self {
        Self {
            is_whole: true,
            ..Self::of(Entry::of(ident))
        }
    }

    /// The same with the cursor in another field.
    pub(crate) const fn in_field(mut self, field: Field) -> Self {
        self.field = field;
        self
    }

    /// Whether the cursor is on a whole field, of which nothing has been entered.
    #[must_use]
    pub fn is_whole(&self) -> bool {
        match self.field {
            Field::Ident => self.is_whole,
            Field::Facility | Field::City => self.words.is_empty(),
        }
    }

    /// Whether the cursor is on an identifier of which no letter has been entered. The small ring opens the lists of
    /// waypoints there when it is turned to the left.
    pub(crate) fn is_blank(&self) -> bool {
        self.field == Field::Ident && (self.is_whole || self.ident.begun().is_empty())
    }

    /// Whether no letter of the identifier is being entered, wherever the cursor is.
    #[must_use]
    pub const fn is_whole_ident(&self) -> bool {
        self.is_whole
    }

    /// Whether the crew looks for an identifier, which several can have, and for which a waypoint can be made if
    /// none has it. Otherwise the one that is shown is meant.
    pub(crate) fn is_by_ident(&self) -> bool {
        self.by == Field::Ident
    }

    /// Whether the database may have what the crew looks for by a name, and not say so, because it cannot be read
    /// there.
    pub(crate) fn may_be_there(&self, index: Index<'_>) -> bool {
        let called = index.called(&self.words, self.by, self.chosen);
        called.is_err_and(may_hide)
    }

    /// Turns the large ring: to another letter or another field, and not beyond the first and the last.
    pub(crate) fn go(&mut self, clicks: i8, found: Option<&Found>) {
        for _ in 0..clicks.unsigned_abs() {
            if clicks > 0 {
                let _is_last = self.go_on(found);
            } else {
                self.go_back();
            }
        }
    }

    /// Goes to the next letter or field. False: this is the last.
    pub(crate) fn go_on(&mut self, found: Option<&Found>) -> bool {
        let next = match self.field {
            Field::Ident if self.is_whole => Field::Facility,
            Field::Ident => {
                let was = self.ident.place;
                if !self.ident.has_ended() {
                    self.ident.go(1);
                }
                if self.ident.place != was {
                    return true;
                }
                Field::Facility
            }
            Field::Facility | Field::City => {
                let shown = found.map(|found| shown_in(self.field, &found.waypoint));
                let more = shown.as_ref().and_then(|text| {
                    let begun = self.words.len();
                    let next = text.get(begun..)?.chars().next()?;
                    let end = begun.saturating_add(next.len_utf8());
                    text.get(..end).filter(|_| begun > 0)
                });
                // The letters are shown as the database writes them, and are taken over like that.
                if let Some(words) = more.and_then(|more| Name::new(more).ok()) {
                    self.words = words;
                    return true;
                }
                if self.field == Field::City {
                    return false;
                }
                Field::City
            }
        };
        self.field = next;
        self.words = Name::EMPTY;
        true
    }

    /// Goes to the last field.
    pub(crate) fn go_to_last(&mut self) {
        self.field = Field::City;
        self.words = Name::EMPTY;
    }

    pub(crate) fn go_back(&mut self) {
        let mut letters = self.words.as_str().chars();
        if letters.next_back().is_some() {
            self.words = Name::new(letters.as_str()).unwrap_or(Name::EMPTY);
            // What is shown need not be the first that begins with fewer letters.
            (self.alike, self.chosen) = (0, 0);
            return;
        }
        match self.field {
            Field::Ident => self.ident.go(-1),
            Field::Facility => self.field = Field::Ident,
            Field::City => self.field = Field::Facility,
        }
    }

    /// Turns the small ring: it chooses the letter at the cursor, and looks in the `index` what begins so now. Where
    /// several have the name that is found, it goes through them first: 02177-03b#s5-3. Basis of the order,
    /// the nearest first: assumed, as is that a turn back goes through them too.
    pub(crate) fn turn(&mut self, clicks: i8, index: Index<'_>) -> Option<Found> {
        if self.field == Field::Ident {
            self.ident.turn(clicks);
            *self = Self::of(self.ident);
            return index.follow(&mut self.ident);
        }
        if self.by != self.field || self.words.is_empty() {
            (self.alike, self.chosen) = (0, 0);
        }
        self.by = self.field;
        let to = self.chosen.checked_add_signed(isize::from(clicks));
        // The clicks that are left when all of one name have been seen.
        let left = match to {
            Some(to) if to < self.alike => {
                self.chosen = to;
                0
            }
            Some(to) => to
                .saturating_sub(self.alike.saturating_sub(1))
                .cast_signed(),
            None => isize::from(clicks).saturating_add_unsigned(self.chosen),
        };
        if left != 0 {
            self.chosen = 0;
            self.near = Some(index.near);
            self.words = turned(&self.words, left);
        }
        let near = self.near.unwrap_or(index.near);
        let called = Index { near, ..index }.called(&self.words, self.field, self.chosen);
        let called = called.unwrap_or_default();
        let ident = called.as_ref().map(|called| called.waypoint.ident);
        self.ident = Entry::of(ident);
        (self.alike, self.chosen) = called
            .as_ref()
            .map_or((0, 0), |called| (called.alike, called.chosen));
        called.map(|called| Found {
            waypoint: called.waypoint,
            has_others: false,
        })
    }
}

/// What a field shows of `waypoint`.
const fn shown_in(field: Field, waypoint: &Waypoint) -> PlaceName {
    match field {
        Field::City => waypoint.city,
        Field::Ident | Field::Facility => waypoint.name,
    }
}

/// `words` with another last letter, so many further on in the order. Without any it begins with the first.
fn turned(words: &Name<MOST>, clicks: isize) -> Name<MOST> {
    let mut before = words.as_str().chars();
    let last = before.next_back().map(|last| last.to_ascii_uppercase());
    let from = ORDER.iter().position(|one| Some(char::from(*one)) == last);
    let to = from.unwrap_or(0).cast_signed().saturating_add(clicks);
    let to = to.rem_euclid(ORDER.len().cast_signed()).cast_unsigned();
    let letter = ORDER.get(to).copied().map_or(' ', char::from);
    Name::written(format_args!("{}{letter}", before.as_str())).unwrap_or(*words)
}

/// The order of the alphabet, small and large letters alike.
fn order(one: &str, other: &str) -> Ordering {
    let large = |letter: u8| letter.to_ascii_uppercase();
    one.bytes().map(large).cmp(other.bytes().map(large))
}

impl Index<'_> {
    /// Those whose facility, or whose city, has the first name of the alphabet that begins with `letters`: the
    /// one at the place `chosen`, the nearest being the first, or the last one where there are fewer. Basis of
    /// the order: assumed, as with the identifiers. A waypoint of the crew has neither. What a database gives
    /// before it fails is left out, and one that finds nothing and has entries that cannot be read has failed.
    fn called(
        &self,
        letters: &str,
        field: Field,
        chosen: usize,
    ) -> Result<Option<Called>, NavDbError> {
        if letters.trim().is_empty() {
            return Ok(None);
        }
        let mut first: Option<(PlaceName, NavPoint, usize)> = None;
        let mut look = |point: &NavPoint, name: &str| {
            let begins = name.get(..letters.len());
            if !begins.is_some_and(|begins| begins.eq_ignore_ascii_case(letters)) {
                return;
            }
            let order = first.as_ref().map(|(first, ..)| order(name, first));
            match order {
                None | Some(Ordering::Less) => {
                    first = PlaceName::new(name)
                        .ok()
                        .map(|name| (name, point.clone(), 1));
                }
                Some(Ordering::Equal) => {
                    if let Some((_, shown, alike)) = &mut first {
                        if *alike <= chosen {
                            *shown = point.clone();
                        }
                        *alike = alike.saturating_add(1);
                    }
                }
                Some(Ordering::Greater) => {}
            }
        };
        let is_city = field == Field::City;
        let mut failed = None;
        let searched =
            self.database
                .searching(letters, is_city, self.near, usize::MAX, &mut |point| {
                    if !self.is_meant(point.kind) {
                        return ControlFlow::Continue(());
                    }
                    let answered = if !is_city {
                        look(point, &point.name);
                        Ok(true)
                    } else if point.kind == PointKind::Airport {
                        let look = &mut |airport: &Airport<'_>| look(point, airport.city);
                        self.database.airport(&point.ident, look)
                    } else {
                        let look = &mut |station: &StationFacts<'_>| look(point, station.city);
                        self.database.station(point, look)
                    };
                    // One that has no city has nothing to look at.
                    if let Err(why) = answered
                        && may_hide(why)
                    {
                        failed = Some(why);
                        return ControlFlow::Break(());
                    }
                    ControlFlow::Continue(())
                })?;
        if let Some(why) = failed {
            return Err(why);
        }
        let Some((_, point, alike)) = first else {
            let is_whole = searched.left_out == 0;
            return if is_whole {
                Ok(None)
            } else {
                Err(NavDbError::Unreadable)
            };
        };
        Ok(Some(Called {
            waypoint: Waypoint::of_the_database(&point, self.database),
            alike,
            chosen: chosen.min(alike.saturating_sub(1)),
        }))
    }
}

#[cfg(test)]
mod tests;
