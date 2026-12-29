// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew writes about a flight plan, which is called by it then.
//!
//! The guide has the knobs edit it, and no more. That they do so as with the name of a waypoint, that the entry
//! begins with the comment that is there, and which letters there are, is assumed.

use avionics_base::memory::Name;

/// The most letters that it has. Basis: assumed, as many as for a waypoint of the crew.
pub const LETTERS: usize = 25;
const BLANK: u8 = b' ';
/// The order in which the small ring goes through the letters, round and round.
const ORDER: [u8; 37] = *b" ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";

/// The comment.
pub type PlanComment = Name<LETTERS>;

/// One that is being entered, with blanks behind it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommentEntry {
    /// The letters.
    pub letters: [u8; LETTERS],
    /// The place of the cursor, from zero.
    pub place: usize,
}

impl CommentEntry {
    /// One that begins with this comment.
    pub(crate) fn of(comment: &PlanComment) -> Self {
        let mut letters = [BLANK; LETTERS];
        for (letter, from) in letters.iter_mut().zip(comment.as_str().bytes()) {
            *letter = from;
        }
        Self { letters, place: 0 }
    }

    /// Goes to another letter, and not beyond the first and the last. There can be blanks between two words.
    pub(crate) fn go(&mut self, clicks: i8) {
        let to = self.place.saturating_add_signed(isize::from(clicks));
        self.place = to.min(LETTERS.saturating_sub(1));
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

    /// All letters with the blanks.
    #[must_use]
    pub fn written(&self) -> &str {
        core::str::from_utf8(&self.letters).unwrap_or_default()
    }

    /// What was entered, without the blanks before and behind it.
    pub(crate) fn comment(&self) -> PlanComment {
        PlanComment::new(self.written().trim()).unwrap_or_default()
    }
}
