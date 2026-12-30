// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The waypoints among which the crew chooses when several have the name that it has entered.

use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;

use super::{LINES, Waypoint};

/// Those that have one identifier, the nearest first.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Duplicates {
    /// Their identifier.
    pub ident: Ident,
    /// Where the aircraft was when the crew asked for them. Those nearest to it come first, and no other
    /// takes the place of the highlighted one because the aircraft moves on.
    pub near: LatLon,
    /// As many of them as the window shows.
    pub lines: [Option<Waypoint>; LINES],
    /// How many are above the first line.
    pub above: usize,
    /// How many there are.
    pub all: usize,
    /// The one that is highlighted, counted from the first of all.
    pub selected: usize,
}

impl Duplicates {
    /// The one that is highlighted.
    #[must_use]
    pub fn chosen(&self) -> Option<&Waypoint> {
        let line = self.selected.checked_sub(self.above)?;
        self.lines.get(line)?.as_ref()
    }
}
