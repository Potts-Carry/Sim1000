// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A course as it is entered, figure by figure.

/// As many figures as a course has.
const FIGURES: usize = 3;

/// The figures that are being entered, from the north of the display, and the one on which the cursor stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CourseEntry {
    /// The figures, each from 0 to 9.
    pub figures: [u8; FIGURES],
    /// The place of the cursor, from zero.
    pub place: usize,
}

impl CourseEntry {
    /// One that begins with this course, or with noughts where that is not known, at its first figure.
    pub(super) fn of(degrees: Option<u16>) -> Self {
        let mut left = degrees.unwrap_or_default();
        let mut figures = [0; FIGURES];
        for figure in figures.iter_mut().rev() {
            *figure = (left % 10) as u8;
            left /= 10;
        }
        Self { figures, place: 0 }
    }

    /// Goes to the next figure. False: this is the last.
    pub(super) fn go_on(&mut self) -> bool {
        let next = self.place.saturating_add(1);
        let is_there = next < FIGURES;
        if is_there {
            self.place = next;
        }
        is_there
    }

    /// Goes to the one before. False: this is the first.
    pub(super) fn go_back(&mut self) -> bool {
        let before = self.place.checked_sub(1);
        self.place = before.unwrap_or_default();
        before.is_some()
    }

    /// Chooses another figure at the cursor, round and round. The first is not above 3, as no course has more.
    /// Basis of both: assumed.
    pub(super) fn turn(&mut self, clicks: i8) {
        let count = if self.place == 0 { 4 } else { 10 };
        if let Some(figure) = self.figures.get_mut(self.place) {
            let to = i16::from(*figure).saturating_add(i16::from(clicks));
            *figure = to.rem_euclid(count) as u8;
        }
    }

    /// The course in whole degrees from 1 to 360, of which 0 is north too. None: the figures are no course.
    #[must_use]
    pub fn degrees(&self) -> Option<u16> {
        let add = |sum: u16, figure: &u8| sum.saturating_mul(10).saturating_add((*figure).into());
        match self.figures.iter().fold(0, add) {
            0 => Some(360),
            degrees @ 1..=360 => Some(degrees),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests;
