// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The airspace boundary outlines in the region of a map: 02177-03b#s5-2 and 02177-03b#s5-4.
//!
//! Each ring is stored in a fixed-size zero-allocation buffer so nothing allocates in this crate.

use core::ops::ControlFlow;

use avionics_base::earth::LatLon;
use avionics_base::navdata::{Airspace, AirspaceClass, NavDb, NavDbError};

use super::marks::{AGAIN, View, is_fault};
use super::{Detail, MapRange, Spot};
use crate::setup::AirspaceKind;

/// Maximum outline vertices kept for one map region. Basis: assumed.
pub(super) const POINTS: usize = 1024;
/// Maximum closed rings kept for one map region. Basis: assumed.
pub(super) const RINGS: usize = 64;
/// Default maximum display range for Class B, C, Restricted, MOA, and Other airspaces, nautical miles.
/// Matches `map/settings/items/tables.rs` defaults (`02177-03b#tab-5-4`).
const WIDE_RANGE_NM: f64 = 50.0;
/// Default maximum display range for Class A and Class D airspaces, nautical miles.
const NARROW_RANGE_NM: f64 = 10.0;

/// One closed boundary ring stored inside [`Airspaces`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AirspaceRing {
    /// Its airspace class.
    pub class: AirspaceClass,
    /// First vertex index in the backing array.
    pub start: u16,
    /// Number of vertices in the ring (the last connects back to the first).
    pub len: u16,
}

/// What was asked last for the airspace layer.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Asked {
    view: View,
}

/// Resident airspace boundary outlines for one map view.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Airspaces {
    points: [Spot; POINTS],
    points_len: usize,
    rings: [Option<AirspaceRing>; RINGS],
    rings_len: usize,
    asked: Option<Asked>,
    /// There were more airspaces or vertices than fit in the fixed buffers.
    pub is_cut: bool,
    /// The database returned a read error while loading outlines.
    pub has_failed: bool,
}

impl Airspaces {
    /// No airspace boundaries.
    pub const NONE: Self = Self {
        points: [Spot::EMPTY; POINTS],
        points_len: 0,
        rings: [None; RINGS],
        rings_len: 0,
        asked: None,
        is_cut: false,
        has_failed: false,
    };

    /// Builds a layer from explicit `(class, ring)` slices, as far as there is room.
    pub fn of<'a>(rings: impl IntoIterator<Item = (AirspaceClass, &'a [Spot])>) -> Self {
        let mut all = Self::NONE;
        for (class, spots) in rings {
            all.push_ring(class, spots.iter().copied());
        }
        all
    }

    /// Iterates every stored ring as `(class, vertices)`.
    pub fn iter(&self) -> impl Iterator<Item = (AirspaceClass, &[Spot])> {
        self.rings.iter().take(self.rings_len).filter_map(|ring| {
            let ring = (*ring)?;
            let start = usize::from(ring.start);
            let end = start.checked_add(usize::from(ring.len))?;
            Some((ring.class, self.points.get(start..end)?))
        })
    }

    /// Whether no rings are stored.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.rings_len == 0
    }

    /// Whether outlines were truncated to fit the fixed buffers.
    #[must_use]
    pub const fn is_cut(&self) -> bool {
        self.is_cut
    }

    /// Whether the last database query failed.
    #[must_use]
    pub const fn has_failed(&self) -> bool {
        self.has_failed
    }

    /// Clears all stored rings and query state.
    pub(super) fn clear(&mut self) {
        self.points_len = 0;
        self.rings
            .iter_mut()
            .take(self.rings_len)
            .for_each(|ring| *ring = None);
        self.rings_len = 0;
        self.asked = None;
        self.is_cut = false;
        self.has_failed = false;
    }

    /// Refreshes airspace outlines when `view` moved or changed range/detail and `may_ask` is true.
    /// Returns true if the database was queried in this step.
    pub(crate) fn follow(
        &mut self,
        view: Option<View>,
        database: &dyn NavDb,
        may_ask: bool,
    ) -> bool {
        let Some(view) = view else {
            self.clear();
            return false;
        };
        if !shows_airspaces(view.detail) {
            if self.rings_len > 0 || self.asked.is_some() {
                self.clear();
            }
            return false;
        }
        let is_due = self.asked.is_none_or(|asked| {
            let passed = view.now.since(asked.view.now);
            let retry = self.has_failed && passed.is_none_or(|passed| passed >= AGAIN);
            retry
                || asked.view.range != view.range
                || asked.view.detail != view.detail
                || !view.is_in(&asked.view)
        });
        if !is_due || !may_ask {
            return false;
        }
        self.fill(&view, database);
        true
    }

    fn fill(&mut self, view: &View, database: &dyn NavDb) {
        self.clear();
        self.asked = Some(Asked { view: *view });
        let reach_nm = view.farthest_nm();
        let range_nm = view.range.metres() / 1_852.0;
        let coarse_nm = (range_nm / 200.0).max(0.05);
        let mut failed = false;
        let mut cut = false;
        let mut ids = [(
            avionics_base::navdata::AirspaceId {
                edition: 0,
                number: 0,
            },
            AirspaceClass::Other,
        ); RINGS];
        let mut ids_len = 0usize;
        let found = database.airspaces(view.at, reach_nm, usize::MAX, &mut |airspace| {
            if !is_shown(airspace, view.range, view.detail) {
                return ControlFlow::Continue(());
            }
            let Some(slot) = ids.get_mut(ids_len) else {
                cut = true;
                return ControlFlow::Break(());
            };
            *slot = (airspace.id, airspace.class);
            ids_len = ids_len.wrapping_add(1);
            ControlFlow::Continue(())
        });
        failed |= found.is_err_and(is_fault);
        if let Ok(found) = found {
            cut |= found.left_out > 0;
        }
        for &(id, class) in ids.iter().take(ids_len) {
            if self.is_full() {
                cut = true;
                break;
            }
            let outline = database.airspace_outline(id, coarse_nm, &mut |ring: &[LatLon]| {
                if !self.push_ring(class, ring.iter().copied().map(Spot::of)) {
                    cut = true;
                    return ControlFlow::Break(());
                }
                ControlFlow::Continue(())
            });
            if let Err(err) = outline {
                failed |= is_fault_outline(err);
            }
        }
        if failed {
            self.points_len = 0;
            self.rings
                .iter_mut()
                .take(self.rings_len)
                .for_each(|ring| *ring = None);
            self.rings_len = 0;
        }
        self.is_cut = cut;
        self.has_failed = failed;
    }

    const fn is_full(&self) -> bool {
        self.rings_len >= RINGS || self.points_len >= POINTS
    }

    fn push_ring(
        &mut self,
        class: AirspaceClass,
        spots: impl ExactSizeIterator<Item = Spot>,
    ) -> bool {
        let count = spots.len();
        if count < 3 {
            return true;
        }
        let Some(end) = self
            .points_len
            .checked_add(count)
            .filter(|&end| end <= POINTS)
        else {
            self.is_cut = true;
            return false;
        };
        let (Ok(start), Ok(len)) = (u16::try_from(self.points_len), u16::try_from(count)) else {
            self.is_cut = true;
            return false;
        };
        let Some(ring_slot) = self.rings.get_mut(self.rings_len) else {
            self.is_cut = true;
            return false;
        };
        let Some(dest) = self.points.get_mut(self.points_len..end) else {
            self.is_cut = true;
            return false;
        };
        for (slot, spot) in dest.iter_mut().zip(spots) {
            *slot = spot;
        }
        *ring_slot = Some(AirspaceRing { class, start, len });
        self.points_len = end;
        self.rings_len = self.rings_len.wrapping_add(1);
        true
    }
}

/// Whether airspaces are shown at this map `detail` level (`02177-03b#tab-5-6`).
#[must_use]
pub const fn shows_airspaces(detail: Detail) -> bool {
    matches!(detail, Detail::All | Detail::Three)
}

/// Whether this `class` is drawn at `range` and `detail`.
#[must_use]
pub fn class_is_shown(class: AirspaceClass, range: MapRange, detail: Detail) -> bool {
    if !shows_airspaces(detail) {
        return false;
    }
    let Some(kind) = AirspaceKind::of(class) else {
        return false;
    };
    let max_nm = match kind {
        AirspaceKind::ClassD => NARROW_RANGE_NM,
        AirspaceKind::ClassB
        | AirspaceKind::ClassC
        | AirspaceKind::Restricted
        | AirspaceKind::Military
        | AirspaceKind::Other => WIDE_RANGE_NM,
    };
    range.metres() <= max_nm * 1_852.0
}

fn is_shown(airspace: &Airspace<'_>, range: MapRange, detail: Detail) -> bool {
    class_is_shown(airspace.class, range, detail)
}

const fn is_fault_outline(error: NavDbError) -> bool {
    is_fault(error)
}

#[cfg(test)]
mod tests;
