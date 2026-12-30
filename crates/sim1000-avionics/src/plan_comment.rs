// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew writes about a flight plan, which is called by it then, or about a waypoint of its own.
//!
//! The guide has the knobs edit both, and no more. That they do so as with the name of a waypoint, that the entry
//! begins with the comment that is there, and which letters there are, is assumed.

use avionics_base::memory::Name;

use crate::user_points::Comment;

/// The most letters that it has. Basis: assumed, as many as for a waypoint of the crew.
pub const LETTERS: usize = 25;
const BLANK: u8 = b' ';
/// Stands for a letter that the entry does not have, as from a file that somebody else has written. Basis: assumed.
const OTHER: u8 = b'?';
/// The order in which the small ring goes through the letters, round and round.
const ORDER: &[u8] = b" ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
/// The same for a waypoint, with the stroke that the system writes there.
const WAYPOINT_ORDER: &[u8] = b" ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789/";

/// The comment.
pub type PlanComment = Name<LETTERS>;

/// One that is being entered, with blanks behind it. Other words of up to `N` letters are entered like it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommentEntry<const N: usize = LETTERS> {
    /// The letters.
    pub letters: [u8; N],
    /// The place of the cursor, from zero.
    pub place: usize,
    order: &'static [u8],
}

const fn is_shown(letter: &u8) -> bool {
    letter.is_ascii_graphic() || *letter == BLANK
}

impl CommentEntry {
    /// One that begins with this comment.
    #[must_use]
    pub fn of(comment: &PlanComment) -> Self {
        Self::of_words(comment)
    }

    /// The same for what is written about a waypoint.
    #[must_use]
    pub fn of_waypoint(comment: &Comment) -> Self {
        Self::with(comment, WAYPOINT_ORDER)
    }
}

impl<const N: usize> CommentEntry<N> {
    /// One that begins with these words and has the letters of a comment.
    pub(crate) fn of_words(words: &str) -> Self {
        Self::with(words, ORDER)
    }

    fn with(comment: &str, order: &'static [u8]) -> Self {
        let mut letters = [BLANK; N];
        for (letter, from) in letters.iter_mut().zip(comment.chars()) {
            *letter = u8::try_from(from).ok().filter(is_shown).unwrap_or(OTHER);
        }
        Self {
            letters,
            place: 0,
            order,
        }
    }

    /// Goes to another letter, and not beyond the first and the last. There can be blanks between two words.
    pub(crate) fn go(&mut self, clicks: i8) {
        let to = self.place.saturating_add_signed(isize::from(clicks));
        self.place = to.min(N.saturating_sub(1));
    }

    /// Chooses another letter at the cursor.
    pub(crate) fn turn(&mut self, clicks: i8) {
        let Some(letter) = self.letters.get_mut(self.place) else {
            return;
        };
        let from = self.order.iter().position(|one| one == letter).unwrap_or(0);
        let to = (from as isize).saturating_add(isize::from(clicks));
        let to = to.rem_euclid(self.order.len() as isize);
        *letter = self.order.get(to as usize).copied().unwrap_or(BLANK);
    }

    /// All letters with the blanks.
    #[must_use]
    pub fn written(&self) -> &str {
        core::str::from_utf8(&self.letters).unwrap_or_default()
    }

    /// What was entered, without the blanks before and behind it.
    pub(crate) fn comment(&self) -> Name<N> {
        Name::new(self.written().trim()).unwrap_or_default()
    }
}
