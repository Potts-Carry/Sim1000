// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the lists with the nearest waypoints have in common on both displays.

use sim_glass::Rgba8;
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::navigation_status::Ahead;
use sim1000_avionics::nearest::{Near, Nobody};

use crate::colours::WHITE;
use crate::placed;

/// What stands where the database cannot be read. Basis: assumed, as in the window of the flight plan.
pub(crate) const UNREADABLE: &str = "Navigation database cannot be read.";
/// What stands at a list to which something may belong that cannot be read. Basis: assumed.
pub(crate) const INCOMPLETE: &str = "INCOMPLETE";

/// What stands where the database has none and does not vouch for having all. Basis: assumed.
pub(crate) const NONE_LISTED: &str = "None in Database";

/// What stands in place of the list. The guide has the first words, and the others are assumed.
pub(crate) const fn nobody(why: Nobody) -> &'static str {
    match why {
        Nobody::NoneNear => "None Within 200nm",
        Nobody::NoneListed => NONE_LISTED,
        Nobody::NoPosition => "NO GPS POSITION",
        Nobody::Unreadable => UNREADABLE,
    }
}

/// The way to a waypoint of the list, and the colour of that.
pub(crate) fn way(near: &Near, is_reckoned: bool) -> (Ahead, Rgba8) {
    let way = if is_reckoned {
        Placed::Reckoned(near.way)
    } else {
        Placed::Measured(near.way)
    };
    placed::coloured(way, WHITE)
}
