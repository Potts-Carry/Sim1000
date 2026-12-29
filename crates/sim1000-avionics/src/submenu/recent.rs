// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The waypoints that the crew has taken last.

use avionics_base::navdata::PointKind;

use super::is_same;
use crate::user_points::UserPoints;
use crate::waypoint::Waypoint;

/// So many are remembered. Basis: assumed.
const MOST: usize = 20;

/// The waypoints that the crew has put into the plan or flown to direct, the last one first and each once.
/// Basis: assumed.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Recent([Option<Waypoint>; MOST]);

impl Recent {
    /// The crew takes this one.
    pub(crate) fn remember(&mut self, waypoint: Waypoint) {
        let before = |one: &Option<Waypoint>| one.is_none_or(|one| is_same(&one, &waypoint));
        // Where it was already, where nothing is yet, or else at the end, whose waypoint falls out.
        let place = self.0.iter().position(before);
        let end = place.map_or(MOST, |place| place.saturating_add(1));
        if let Some(moved @ [_, ..]) = self.0.get_mut(..end) {
            moved.rotate_right(1);
            if let Some(first) = moved.first_mut() {
                *first = Some(waypoint);
            }
        }
    }

    /// All of them. One of the crew is as it is now, and is left out once it is deleted.
    pub(super) fn all(&self, points: &UserPoints) -> impl Iterator<Item = Waypoint> {
        self.0.iter().flatten().filter_map(|waypoint| {
            if waypoint.kind == PointKind::User {
                points.get(waypoint.ident).map(Waypoint::of_the_crew)
            } else {
                Some(*waypoint)
            }
        })
    }
}
