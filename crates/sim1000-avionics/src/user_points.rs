// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The waypoints that the crew has made.
//!
//! A host keeps them from one deck to the next, without the temporary ones.

use avionics_base::earth::LatLon;
use avionics_base::memory::{Ident, List, Name};

mod reference;

pub use reference::{FARTHEST, Radial, Reference, ReferenceKind};
pub(crate) use reference::{NoPlace, nearest};

/// How many there can be.
pub const MOST: usize = 1_000;
/// The most letters of a name, which is as long as that in the question whether to make it.
pub const LETTERS: usize = 6;
/// What the crew writes about one.
pub type Comment = Name<25>;

/// A waypoint of the crew.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UserPoint {
    /// Its name.
    pub ident: Ident,
    /// Where it is.
    pub at: LatLon,
    /// From what its place followed when it was made or moved. It stays there, whatever becomes of that.
    pub reference: Reference,
    /// What is written about it.
    pub comment: Comment,
    /// It goes when the displays lose their power.
    pub is_temporary: bool,
}

impl UserPoint {
    /// The same at another place, which follows from this reference. The comment follows too, unless the crew has
    /// written another one.
    pub(crate) fn moved(self, reference: Reference, at: LatLon) -> Self {
        let is_ours = self.comment == self.reference.comment();
        Self {
            at,
            reference,
            comment: if is_ours {
                reference.comment()
            } else {
                self.comment
            },
            ..self
        }
    }
}

/// Why creating a user waypoint failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MakeError {
    /// All [`MOST`] places are already occupied.
    Full,
    /// A waypoint with that identifier already exists.
    Exists,
    /// The active flight plan has one with that identifier at another place, or it is flown to.
    Flown,
    /// The identifier is empty or the coordinates are off the earth.
    Invalid,
}

/// Fills the places that have no waypoint. Nothing shows it.
const SPARE: UserPoint = UserPoint {
    ident: Ident::EMPTY,
    at: LatLon::new(0.0, 0.0),
    reference: Reference::Place,
    comment: Comment::EMPTY,
    is_temporary: false,
};

/// All of them, in the order of their names. They are large: a second one is brought up to them with
/// `clone_from`, where it lies.
#[derive(Debug, PartialEq)]
pub struct UserPoints(List<UserPoint, MOST>);

impl Default for UserPoints {
    fn default() -> Self {
        Self::NONE
    }
}

impl Clone for UserPoints {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }

    fn clone_from(&mut self, source: &Self) {
        self.0.clone_from(&source.0);
    }
}

impl UserPoints {
    /// Without any. As a constant it is written where it is to lie.
    pub(crate) const NONE: Self = Self(List::with_room(SPARE));

    /// All of them.
    #[must_use]
    pub fn all(&self) -> &[UserPoint] {
        self.0.items()
    }

    /// The one with this name.
    #[must_use]
    pub fn get(&self, ident: Ident) -> Option<&UserPoint> {
        self.all().get(self.place(ident).ok()?)
    }

    /// The first one whose name begins with these letters.
    pub(crate) fn beginning(&self, letters: &str) -> Option<&UserPoint> {
        let all = self.all();
        let place = all.partition_point(|point| point.ident.as_str() < letters);
        let point = all.get(place)?;
        point.ident.starts_with(letters).then_some(point)
    }

    /// Where the one with this name is, or would be.
    pub(crate) fn place(&self, ident: Ident) -> Result<usize, usize> {
        let name = ident.as_str();
        self.all()
            .binary_search_by(|point| point.ident.as_str().cmp(name))
    }

    /// Makes one without a reference. False where [`try_add`](Self::try_add) returns an error.
    #[cfg(test)]
    pub(crate) fn make(&mut self, ident: Ident, at: LatLon) -> bool {
        self.add(UserPoint { ident, at, ..SPARE })
    }

    /// Adds one, reporting whether the list is full, the name is taken, or the input is invalid.
    pub(crate) fn try_add(&mut self, point: UserPoint) -> Result<(), MakeError> {
        if point.ident.is_empty() || !point.at.is_on_earth() {
            return Err(MakeError::Invalid);
        }
        match self.place(point.ident) {
            Ok(_) => Err(MakeError::Exists),
            Err(place) => self.0.insert(place, point).map_err(|_| MakeError::Full),
        }
    }

    /// Adds one as it is, as a host does with those that it has kept. False: there is no room, it has no
    /// name, its name is taken or it is nowhere on the earth.
    pub fn add(&mut self, point: UserPoint) -> bool {
        self.try_add(point).is_ok()
    }

    /// Puts `point` in the place of the one with its name. False: there is none, or it is nowhere on the earth.
    pub(crate) fn replace(&mut self, point: UserPoint) -> bool {
        let place = self.place(point.ident).ok();
        let place = place.filter(|_| point.at.is_on_earth());
        place.is_some_and(|place| {
            let only = place..place.saturating_add(1);
            self.0.splice(only, &[point]).is_ok()
        })
    }

    /// Gives the waypoint `from` another name, which none of the others may have. One that has gone in between is not
    /// missed.
    pub(crate) fn rename(&mut self, from: Ident, to: Ident) -> Result<(), MakeError> {
        let Some(point) = self.get(from).copied() else {
            return Ok(());
        };
        if self.get(to).is_some() {
            return Err(MakeError::Exists);
        }
        self.delete(from);
        self.try_add(UserPoint { ident: to, ..point })
    }

    /// Lets it go with the power, or stay.
    pub(crate) fn turn_temporary(&mut self, ident: Ident) {
        if let Some(point) = self.get(ident).copied() {
            let is_temporary = !point.is_temporary;
            self.replace(UserPoint {
                is_temporary,
                ..point
            });
        }
    }

    /// Deletes one.
    pub(crate) fn delete(&mut self, ident: Ident) {
        if let Ok(place) = self.place(ident) {
            self.0.remove(place);
        }
    }

    /// Deletes all of them.
    pub(crate) fn delete_all(&mut self) {
        self.0.retain(|_| false);
    }

    /// Both displays are dark: the temporary ones go.
    pub(crate) fn lose_power(&mut self) {
        self.0.retain(|point| !point.is_temporary);
    }
}

#[cfg(test)]
mod tests;
