// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the sign of a waypoint tells of it.

use avionics_base::navdata::{NavPoint, NavaidKind, PointKind};

use super::Waypoint;

/// An airport without a tower whose longest runway is shorter than this is a small one: 02177-03b#tab-5-3.
const SMALL_FT: f64 = 5_000.0;

/// What there is to see on the sign of a waypoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sign {
    /// What the waypoint is.
    pub kind: PointKind,
    /// An airport with a control tower.
    pub is_towered: bool,
    /// An airport with services.
    pub has_services: bool,
    /// A small airport. One whose runways are not known is none.
    pub is_small: bool,
    /// What a navaid sends, where the database marks it.
    pub sends: Option<NavaidKind>,
}

impl Sign {
    /// That of a point, of which something else tells the rest.
    pub(crate) fn of(point: &NavPoint, has_services: bool, sends: Option<NavaidKind>) -> Self {
        let is_short = point.longest_runway_ft.is_some_and(|ft| ft < SMALL_FT);
        Self {
            kind: point.kind,
            is_towered: point.towered,
            has_services,
            is_small: point.kind == PointKind::Airport && !point.towered && is_short,
            sends,
        }
    }
}

impl Waypoint {
    /// Its sign.
    #[must_use]
    pub fn sign(&self) -> Sign {
        Sign::of(&self.point(), self.has_services, self.sends)
    }
}
