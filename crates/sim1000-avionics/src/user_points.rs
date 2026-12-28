// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The waypoints that the crew has made.
//!
//! A host keeps them from one deck to the next, without the temporary ones.

use avionics_base::earth::LatLon;
use avionics_base::memory::{Ident, List, Name};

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
    /// What is written about it.
    pub comment: Comment,
    /// It goes when the displays lose their power.
    pub is_temporary: bool,
}

/// Why creating a user waypoint failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MakeError {
    /// All [`MOST`] places are already occupied.
    Full,
    /// A waypoint with that identifier already exists.
    Exists,
    /// The identifier is empty or the coordinates are off the earth.
    Invalid,
}

/// Fills the places that have no waypoint. Nothing shows it.
const SPARE: UserPoint = UserPoint {
    ident: Ident::EMPTY,
    at: LatLon::new(0.0, 0.0),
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

    /// Makes one. False where [`try_make`](Self::try_make) returns an error.
    #[cfg(test)]
    pub(crate) fn make(&mut self, ident: Ident, at: LatLon) -> bool {
        self.try_make(ident, at).is_ok()
    }

    /// Makes one, reporting whether the list is full, the name is taken, or the input is invalid.
    pub(crate) fn try_make(&mut self, ident: Ident, at: LatLon) -> Result<(), MakeError> {
        if ident.is_empty() || !at.is_on_earth() {
            return Err(MakeError::Invalid);
        }
        match self.place(ident) {
            Ok(_) => Err(MakeError::Exists),
            Err(place) => self
                .0
                .insert(place, UserPoint { ident, at, ..SPARE })
                .map_err(|_| MakeError::Full),
        }
    }

    /// Adds one as it is, as a host does with those that it has kept. False: there is no room, it has no
    /// name, its name is taken or it is nowhere on the earth.
    pub fn add(&mut self, point: UserPoint) -> bool {
        let ident = point.ident;
        match self.place(ident) {
            Err(place) if !ident.is_empty() && point.at.is_on_earth() => {
                self.0.insert(place, point).is_ok()
            }
            _ => false,
        }
    }

    /// Lets it go with the power, or stay.
    pub(crate) fn turn_temporary(&mut self, ident: Ident) {
        if let Ok(place) = self.place(ident)
            && let Some(mut point) = self.0.remove(place)
        {
            point.is_temporary = !point.is_temporary;
            // There is room, as it was there before.
            let _put_back = self.0.insert(place, point);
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
