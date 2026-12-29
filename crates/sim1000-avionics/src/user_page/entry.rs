// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A name as it is entered, letter by letter.

use avionics_base::memory::Ident;

use crate::user_points::LETTERS;

const BLANK: u8 = b' ';
/// The order in which the small ring goes through the letters, round and round. Basis: assumed, as in the
/// other entries.
const ORDER: &[u8; 37] = b" ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";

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
