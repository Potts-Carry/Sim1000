// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A number as it is entered on the page, figure by figure.

/// As many figures as the longest number has.
const MOST: usize = 8;

/// What a number can be: whether it has a sign, and the largest figure at each of its places.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Shape {
    pub(crate) has_sign: bool,
    pub(crate) largest: &'static [u8],
}

/// The figures that are being entered, and the one on which the cursor stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    shape: Shape,
    is_minus: bool,
    figures: [u8; MOST],
    /// The place of the cursor, from zero. A sign has the first.
    pub place: usize,
}

impl Entry {
    /// One that begins with this number at its first place. Without a number it begins with noughts.
    pub(crate) fn of(number: Option<i32>, shape: Shape) -> Self {
        let number = number.unwrap_or_default();
        let mut left = number.unsigned_abs();
        let mut figures = [0; MOST];
        for figure in figures.iter_mut().take(shape.largest.len()).rev() {
            *figure = (left % 10) as u8;
            left /= 10;
        }
        Self {
            shape,
            is_minus: number < 0,
            figures,
            place: 0,
        }
    }

    /// The same with the sign of a number below zero, which noughts can have too.
    pub(crate) const fn negative(mut self) -> Self {
        self.is_minus = self.shape.has_sign;
        self
    }

    /// Goes so many places on, and not beyond the first and the last.
    pub(crate) fn go(&mut self, clicks: i8) {
        let signs = usize::from(self.shape.has_sign);
        let last = signs
            .saturating_add(self.shape.largest.len())
            .saturating_sub(1);
        let to = self.place.saturating_add_signed(isize::from(clicks));
        self.place = to.min(last);
    }

    /// Chooses another figure at the cursor, round and round, or the other sign.
    pub(crate) fn turn(&mut self, clicks: i8) {
        let place = self.place.checked_sub(usize::from(self.shape.has_sign));
        let Some(place) = place else {
            self.is_minus ^= clicks % 2 != 0;
            return;
        };
        let its = self.figures.get_mut(place);
        if let Some((figure, largest)) = its.zip(self.shape.largest.get(place)) {
            let count = i16::from(*largest).saturating_add(1);
            let to = i16::from(*figure).saturating_add(i16::from(clicks));
            *figure = to.checked_rem_euclid(count).unwrap_or_default() as u8;
        }
    }

    /// The number that stands there.
    #[must_use]
    pub fn number(&self) -> i32 {
        let add = |sum: i32, figure: &u8| sum.saturating_mul(10).saturating_add((*figure).into());
        let figures = self.figures.iter().take(self.shape.largest.len());
        let number = figures.fold(0, add);
        if self.is_minus {
            number.saturating_neg()
        } else {
            number
        }
    }

    /// What stands at each place, the sign first if there is one.
    pub fn letters(&self) -> impl Iterator<Item = char> {
        let sign = if self.is_minus { '-' } else { '+' };
        let figures = self.figures.into_iter().take(self.shape.largest.len());
        let figures = figures.map(|figure| char::from(b'0'.saturating_add(figure)));
        self.shape
            .has_sign
            .then_some(sign)
            .into_iter()
            .chain(figures)
    }
}

#[cfg(test)]
mod tests;
