// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window with the place at which the pointer of a map points:
//! 02177-03b#s5-5-selecting-a-waypoint-as-a-direct-to-destination-using-the.

use avionics_base::memory::Ident;
use avionics_base::navdata::{NavPoint, PointKind};

use super::{DirectTo, Origin};
use crate::flight_plan::FlightPlan;
use crate::map::Pointed;
use crate::waypoint::{Index, Waypoint};

/// What a place is called at which there is no waypoint.
const NAME: &str = "MAPWPT";

impl DirectTo {
    /// It opens with the waypoint there, or with one that is made of the place when the aircraft flies to it.
    pub(crate) fn pointed(pointed: &Pointed, plan: &FlightPlan, index: Index<'_>) -> Self {
        let found = pointed.waypoint(index);
        let origin = if found.is_some() {
            Origin::Chosen
        } else {
            Origin::Pointed
        };
        let of_the_place = || {
            let name = Ident::new(NAME).unwrap_or_default();
            let point = NavPoint::new(name, PointKind::User, pointed.at);
            Waypoint::of_the_database(&point, index.database())
        };
        let page = Some(found.unwrap_or_else(of_the_place));
        Self {
            origin,
            ..Self::open(None, page, plan, index.database())
        }
    }
}
