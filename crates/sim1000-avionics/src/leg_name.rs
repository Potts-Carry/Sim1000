// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What stands in a list for a leg, also for one that ends at no waypoint.
//!
//! Not here yet: what a leg is called that ends at a distance or a bearing from a station, or where the next one
//! begins. The guide does not say it.

use avionics_base::legs::{End, Path};
use avionics_base::memory::Ident;
use avionics_base::navdata::FixRole;
use avionics_plan::{LegSource, PlanLeg};

/// What ends a leg.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LegEnd {
    /// This waypoint.
    Point(Ident),
    /// An altitude in feet that is climbed through.
    Altitude(u32),
    /// The crew.
    ByHand,
    /// Something for which there is no name here.
    #[default]
    Nameless,
}

/// A leg as a list names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LegName {
    /// What ends it.
    pub end: LegEnd,
    /// It is flown on a heading, so that the wind moves the aircraft aside.
    pub is_heading: bool,
    /// What its waypoint is for.
    pub role: FixRole,
    /// It lies on the way of the plan so many nautical miles behind the waypoint of this name, or before it where that is
    /// below zero.
    pub along_nm: Option<i16>,
    /// It is a holding pattern leg (published or crew-defined, `FPL-162`).
    pub is_hold: bool,
}

impl LegName {
    pub(crate) fn of(leg: &PlanLeg) -> Self {
        let its = leg.leg();
        let end = match (its.end(), leg.ends_at()) {
            (_, Some(point)) => LegEnd::Point(point.ident),
            // As a number it holds every altitude, and one that is none becomes zero.
            (End::Altitude(feet), None) => LegEnd::Altitude((feet + 0.5) as u32),
            (End::Crew, None) => LegEnd::ByHand,
            _ => LegEnd::Nameless,
        };
        let is_hold = matches!(its.path(), Path::Hold { .. })
            || matches!(leg.source(), LegSource::CrewHold { .. });
        Self {
            end,
            is_heading: matches!(its.path(), Path::Heading { .. }),
            role: leg.role(),
            along_nm: match leg.source() {
                LegSource::Along(way) => Some(libm::round(way.nm) as i16),
                LegSource::Own | LegSource::Airway(_) | LegSource::CrewHold { .. } => None,
            },
            is_hold,
        }
    }

    /// The waypoint at its end.
    #[must_use]
    pub const fn ident(&self) -> Option<Ident> {
        match self.end {
            LegEnd::Point(ident) => Some(ident),
            LegEnd::Altitude(_) | LegEnd::ByHand | LegEnd::Nameless => None,
        }
    }
}
