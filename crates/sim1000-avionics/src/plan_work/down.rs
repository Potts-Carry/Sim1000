// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Whether to go down at once to the altitude of a point: 02177-03b#s5-5-activating-a-vertical-navigation-direct-to.
//!
//! The question belongs to the list, and the way down to the deck: here is what the crew has confirmed until that
//! takes it.

use avionics_plan::LegId;

use super::{PlanQuestion, PlanWork, Step};
use crate::altitude_entry::CrossingAltitude;
use crate::flight_plan::Navigation;
use crate::leg_name::LegName;

impl PlanWork {
    /// Asks it of the end of this leg.
    pub(crate) fn ask_down(
        &mut self,
        (leg, altitude): (LegId, CrossingAltitude),
        navigation: &Navigation,
    ) {
        let mut legs = navigation.plan().legs().iter();
        if let Some(its) = legs.find(|one| one.id() == leg) {
            let to = PlanQuestion::Down(LegName::of(its), altitude);
            self.step = Step::Down(leg, to, true);
        }
    }

    /// The leg to whose end the crew has just confirmed to go down, once.
    pub(crate) const fn take_down(&mut self) -> Option<LegId> {
        self.goes_down.take()
    }
}
