// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The way down of the plan, as the autopilot reads it.

use avionics_afcs::inputs::{Descent, DescentBar, DescentPath};
use avionics_plan::{LegId, NoDescent};

use super::{VerticalNavigation, Way, Without};

/// What keeps the autopilot from flying it. None: there is nothing to descend to.
const fn bar(why: Without) -> Option<DescentBar> {
    Some(match why {
        Without::Cancelled => DescentBar::TurnedOff,
        Without::Reckoned => DescentBar::DeadReckoning,
        // Neither is known where one display stands in for both: VNV-040.
        Without::InReversion | Without::NoTrack => DescentBar::NoGuidance,
        Without::BesideCourse => DescentBar::BesidePlan,
        Without::OffTrack => DescentBar::AcrossPlan,
        Without::TooLow => DescentBar::EndsAbove,
        Without::Path(why) => match why {
            NoDescent::NoCrossing | NoDescent::Passed => return None,
            NoDescent::Suspended => DescentBar::PlanWaits,
            NoDescent::Gap(_) => DescentBar::LegWithoutPath,
            NoDescent::NoPlace => DescentBar::NoPlace,
            NoDescent::NoAltitude => DescentBar::NoAltitude,
            NoDescent::Unable(_) => DescentBar::TooSteep,
        },
    })
}

impl VerticalNavigation {
    /// The leg to the end of which the plan leads down.
    pub(crate) fn end(&self) -> Option<LegId> {
        self.way.map(|way| way.leg)
    }

    /// The way down for the autopilot, where the place to which it leads has this number, and the altimeter shows so much
    /// more than the altitude above the sea, feet.
    pub(crate) fn followed(&self, end: u32, shown_ft: f64) -> Option<Descent> {
        let barred = match self.found {
            Ok(Way { descent: None, .. }) => Some(DescentBar::TooSteep),
            Ok(_) => None,
            Err(why) => Some(bar(why)?),
        };
        Some(Descent {
            path: self.way.and_then(|way| self.path_of(&way, end, shown_ft)),
            barred,
            // The guide has no such condition.
            is_along_plan: false,
        })
    }

    fn path_of(&self, way: &Way, end: u32, shown_ft: f64) -> Option<DescentPath> {
        let descent = way.descent?;
        // What the crew is not shown is not flown either: AFC-163.
        let is_shown = self.found.is_ok() && self.shows == Some(way.leg);
        Some(DescentPath {
            end,
            target_ft: descent.crossing.ft + shown_ft,
            is_direct: descent.is_direct,
            goes_on: descent.next.is_some(),
            above_ft: is_shown.then_some(descent.above_path_ft),
            // The guide has no such condition.
            is_near_end: false,
            path_fpm: -descent.path_fpm?,
        })
    }
}
