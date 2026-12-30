// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The waypoint that a sign on a map stands for.

use avionics_base::memory::Ident;
use avionics_base::navdata::{NavPoint, PointKind};

use super::{Index, Waypoint};
use crate::map::{Mark, Pointed, Spot};

impl Pointed {
    /// The waypoint at which the pointer points. None: there is none, or the crew has deleted it.
    pub(crate) fn waypoint(&self, index: Index<'_>) -> Option<Waypoint> {
        self.under.and_then(|mark| waypoint(&mark, index))
    }
}

/// While the database does not tell of it, it is what the map knows: its name, what it is and where.
fn waypoint(mark: &Mark, index: Index<'_>) -> Option<Waypoint> {
    let ident = Ident::new(mark.name.as_str()).ok();
    let ident = ident.filter(|ident| !ident.is_empty())?;
    let (kind, at) = (mark.sign.kind, mark.at.place());
    let named = index.as_from(at).of(kind).duplicates(ident, 0, 0);
    let nearest = named.and_then(|all| all.chosen().copied());
    let is_it = |found: &Waypoint| Spot::of(found.at).is_near(mark.at);
    nearest.filter(is_it).or_else(|| {
        let point = NavPoint::new(ident, kind, at);
        (kind != PointKind::User).then(|| Waypoint::of_the_database(&point, index.database()))
    })
}
