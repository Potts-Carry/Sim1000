// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Whether the flight is over an ocean, which is where no airport is near.

use core::ops::ControlFlow;

use avionics_base::earth::LatLon;
use avionics_base::navdata::{Ended, Found, NEAREST_NM, NavDb};

/// After so many nautical miles the airports are looked for anew. The search goes through a wide area, and one in
/// each step would be for nothing. Basis: assumed.
const AGAIN_NM: f64 = 1.0;

/// What was found when it was looked for last.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Ocean {
    looked_at: Option<LatLon>,
    is_there: bool,
}

impl Ocean {
    pub(super) const NONE: Self = Self {
        looked_at: None,
        is_there: false,
    };

    /// Whether the nearest airport was too far away there. Any that the database gives with a runway counts, which
    /// is assumed.
    pub(super) const fn is_there(&self) -> bool {
        self.is_there
    }

    /// Looks for an airport near this place.
    pub(super) fn look(&mut self, at: LatLon, database: &dyn NavDb) {
        let is_near = |before: LatLon| before.distance_nm(at) < AGAIN_NM;
        if self.looked_at.is_some_and(is_near) {
            return;
        }
        let mut has_one = false;
        let found = database.airports_within(at, NEAREST_NM, 1, &mut |_| {
            has_one = true;
            ControlFlow::Break(())
        });
        *self = Self {
            looked_at: Some(at),
            is_there: !has_one && found.is_ok_and(is_whole),
        };
    }
}

/// Whether nothing was missed. A database that is not there, or not for this area, tells of no ocean.
fn is_whole(found: Found) -> bool {
    found.ended == Ended::All && found.left_out == 0 && found.covered
}
