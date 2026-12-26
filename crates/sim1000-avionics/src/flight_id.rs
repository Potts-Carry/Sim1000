// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The name under which the flight goes on the radio, which the crew enters in the window of the references.
//!
//! No unit is told of it yet: the transponder of the simulators has no place for it.

/// The most letters that it has.
pub const LETTERS: usize = 7;
const BLANK: u8 = b' ';
/// The order in which the small ring goes through the letters, round and round. Basis: assumed.
const ORDER: [u8; 37] = *b" ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";

/// Up to seven letters and figures, and blanks for the rest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Letters([u8; LETTERS]);

impl Default for Letters {
    fn default() -> Self {
        Self([BLANK; LETTERS])
    }
}

impl Letters {
    /// All seven, with the blanks.
    pub fn all(&self) -> &str {
        core::str::from_utf8(&self.0).unwrap_or_default()
    }

    /// Those before the blanks at the end; empty when there is none.
    pub fn written(&self) -> &str {
        self.all().trim_end()
    }

    /// The same without the blanks between them.
    fn joined(&self) -> Self {
        let mut joined = Self::default();
        let letters = self.0.iter().filter(|letter| **letter != BLANK);
        for (to, letter) in joined.0.iter_mut().zip(letters) {
            *to = *letter;
        }
        joined
    }
}

/// What is being entered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    /// The letters so far.
    pub letters: Letters,
    /// The one on which the cursor stands, counted from zero.
    pub place: usize,
}

/// The identification of the flight. At first there is none. Basis: assumed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FlightId {
    /// The one that counts.
    pub letters: Letters,
    /// What the crew enters and has not confirmed yet.
    pub entry: Option<Entry>,
}

impl FlightId {
    /// Turns the small ring: the letter under the cursor becomes another. An entry begins with the first
    /// letter of the one that counts. Basis of that: assumed.
    pub(crate) fn turn(&mut self, clicks: i8) {
        if clicks == 0 {
            return;
        }
        let first = Entry {
            letters: self.letters,
            place: 0,
        };
        let entry = self.entry.get_or_insert(first);
        let Some(letter) = entry.letters.0.get_mut(entry.place) else {
            return;
        };
        let from = ORDER.iter().position(|one| one == letter).unwrap_or(0);
        let count = ORDER.len() as isize;
        let to = (from as isize).saturating_add(isize::from(clicks));
        let to = ORDER.get(to.rem_euclid(count) as usize);
        *letter = to.copied().unwrap_or(BLANK);
    }

    /// Turns the large ring, which moves the cursor from letter to letter. Tells whether there is an entry
    /// at all.
    pub(crate) fn go(&mut self, clicks: i8) -> bool {
        let Some(entry) = &mut self.entry else {
            return false;
        };
        let to = entry.place.saturating_add_signed(isize::from(clicks));
        entry.place = to.min(LETTERS.saturating_sub(1));
        true
    }

    /// Confirms what was entered, without its blanks.
    pub(crate) fn enter(&mut self) {
        if let Some(entry) = self.entry.take() {
            self.letters = entry.letters.joined();
        }
    }
}

#[cfg(test)]
mod tests;
