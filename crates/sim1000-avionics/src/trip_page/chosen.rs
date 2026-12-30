// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A place that the crew has chosen in a field of a page.

use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;

use super::End;
use crate::waypoint::Waypoint;

/// What stands in the field.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) enum Chosen {
    #[default]
    Nothing,
    Here,
    Waypoint(Ident, LatLon),
}

impl Chosen {
    /// The waypoint.
    pub(crate) const fn of(waypoint: &Waypoint) -> Self {
        Self::Waypoint(waypoint.ident, waypoint.at)
    }

    /// How it is shown.
    pub(crate) const fn end(self) -> End {
        match self {
            Self::Nothing => End::Unknown,
            Self::Here => End::Here,
            Self::Waypoint(ident, _) => End::Waypoint(ident),
        }
    }

    /// Where it is, with the aircraft `here`.
    pub(crate) const fn at(self, here: Option<LatLon>) -> Option<LatLon> {
        match self {
            Self::Nothing => None,
            Self::Here => here,
            Self::Waypoint(_, at) => Some(at),
        }
    }
}
