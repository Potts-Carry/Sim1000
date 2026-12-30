// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Places on a map, and so many things that stand on it.

use avionics_base::earth::{LatLon, wrap_180};

/// Parts of a degree that a place is counted in. One of them is a hundredth of a metre.
const PARTS: f64 = 1e7;

/// The maps end at this latitude, north and south, and no pole is on them: requirement MAP-289. The world of
/// Mercator, which is as high as it is wide, ends 0.05 degrees farther on.
const EDGE_DEG: f64 = 85.0;

/// Whether a place of the earth is on the maps.
#[must_use]
pub fn is_on_maps(at: LatLon) -> bool {
    at.is_on_earth() && at.lat_deg.abs() <= EDGE_DEG
}

/// A place in few bytes, since a map has many.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Spot {
    north: i32,
    east: i32,
}

impl Spot {
    /// That of a place on the earth. A longitude beyond the date line is that on its other side.
    #[must_use]
    pub fn of(at: LatLon) -> Self {
        Self {
            north: (at.lat_deg.clamp(-90.0, 90.0) * PARTS) as i32,
            east: (wrap_180(at.lon_deg) * PARTS) as i32,
        }
    }

    /// It in degrees.
    #[must_use]
    pub fn place(self) -> LatLon {
        LatLon::new(f64::from(self.north) / PARTS, f64::from(self.east) / PARTS)
    }
}

/// Up to `N` things, which can be copied where they lie.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Few<T, const N: usize> {
    items: [Option<T>; N],
    len: usize,
    /// There were more than have room.
    pub is_cut: bool,
}

impl<T: Copy, const N: usize> Few<T, N> {
    /// None of them.
    pub(super) const NONE: Self = Self {
        items: [None; N],
        len: 0,
        is_cut: false,
    };

    /// These, as far as there is room for them.
    pub fn of(items: impl IntoIterator<Item = T>) -> Self {
        let mut few = Self::NONE;
        items.into_iter().for_each(|item| few.push(item));
        few
    }

    /// All of them, in their order.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.items.iter().flatten()
    }

    /// All of them, to be changed.
    pub(super) fn iter_mut(&mut self) -> impl Iterator<Item = &mut T> {
        self.items.iter_mut().flatten()
    }

    /// Puts one behind the others. Without room it is left out, and [`is_cut`](Self::is_cut) says so.
    pub(super) fn push(&mut self, item: T) {
        if let Some(room) = self.items.get_mut(self.len) {
            *room = Some(item);
            self.len = self.len.saturating_add(1);
        } else {
            self.is_cut = true;
        }
    }

    /// Leaves none.
    pub(super) fn clear(&mut self) {
        self.items
            .iter_mut()
            .take(self.len)
            .for_each(|item| *item = None);
        self.len = 0;
        self.is_cut = false;
    }
}
