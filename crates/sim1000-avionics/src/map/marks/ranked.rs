// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Which of the symbols of a region have room when there are too many.

use core::cmp::Ordering;

use crate::map::Few;
use crate::map::few::shift_in;

/// How much a symbol matters: first by its class, of which the lowest comes first, and in that by how near it is to the
/// middle of the map.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Rank {
    pub(super) class: u8,
    pub(super) far: f64,
}

impl Rank {
    /// Where there is no symbol yet.
    const NOTHING: Self = Self {
        class: u8::MAX,
        far: f64::INFINITY,
    };

    /// One of a kind without classes, so far away.
    pub(super) const fn of(far: f64) -> Self {
        Self { class: 0, far }
    }

    fn order(&self, other: &Self) -> Ordering {
        let class = self.class.cmp(&other.class);
        class.then(self.far.total_cmp(&other.far))
    }
}

/// Fills a list with those that matter most, these first, in whatever order they are offered.
pub(super) struct Ranked<'a, T, const N: usize> {
    its: &'a mut Few<T, N>,
    ranks: [Rank; N],
}

impl<'a, T: Copy, const N: usize> Ranked<'a, T, N> {
    /// For this list, which is empty.
    pub(super) const fn of(its: &'a mut Few<T, N>) -> Self {
        Self {
            its,
            ranks: [Rank::NOTHING; N],
        }
    }

    /// Takes what `make` gives if there is room for it, or if it matters more than the last one, which then goes. It is
    /// made only then.
    pub(super) fn offer(&mut self, rank: Rank, make: impl FnOnce() -> Option<T>) {
        let place = self.ranks.partition_point(|its| its.order(&rank).is_le());
        if place >= N {
            self.its.is_cut = true;
        } else if let Some(item) = make() {
            self.its.insert(place, item);
            shift_in(self.ranks.get_mut(place..).unwrap_or_default(), rank);
        }
    }
}

#[cfg(test)]
mod tests;
