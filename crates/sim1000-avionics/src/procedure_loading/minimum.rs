// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The minimum altitude of the approach that is chosen on the page, with the temperature that corrects it.
//!
//! The approach that is flown has its own meanwhile. So what the crew sets here counts once the approach is loaded, and
//! goes with the page or with another choice until then.

use super::open::Loading;
use super::{Cursor, PageMinimum};
use crate::around::Around;
use crate::flight_plan::FlightPlan;
use crate::minimum_altitude::{Approach, Compensated, Minimum, MinimumAltitude, MinimumOf};
use crate::temperature_compensation::EnteredTemperature;

/// What the crew has set on the page. None: nothing, and what is in force is shown, if that is for this approach.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Set {
    minimum: Option<Minimum>,
    temperature: Option<EnteredTemperature>,
}

impl Loading {
    /// Which approach is chosen: its airport, and what the crew calls it.
    fn approach(&self) -> Option<Approach> {
        let chosen = self.airport.zip(self.selection);
        chosen.map(|(at, own)| (at.waypoint.ident, own.titled.title))
    }

    /// The minimum altitude of the approach that is chosen, where this one is in force. Another one begins without.
    pub(super) fn minimum(&self, (in_force, of): (&Minimum, &MinimumOf)) -> Minimum {
        let own = || of.is_for(self.approach()).then_some(*in_force);
        self.set.minimum.or_else(own).unwrap_or_default()
    }

    /// Turns the box of this `cursor`.
    pub(super) fn turn_minimum(&mut self, cursor: Cursor, clicks: i8, around: &Around<'_>) {
        if cursor == Cursor::MinimumCelsius {
            if let Some(airport) = &self.airport {
                let mut celsius = self.set.temperature.unwrap_or(around.plan.temperature());
                celsius.turn(clicks, &airport.waypoint.point());
                self.set.temperature = Some(celsius);
            }
            return;
        }
        let mut minimum = self.minimum((around.minimum, around.minimum_of));
        if cursor == Cursor::Minimum {
            minimum.choose(clicks);
        } else {
            minimum.turn(clicks);
        }
        self.set.minimum = Some(minimum);
    }

    /// Puts into force what was set here, now that the approach is in the plan. Where nothing was, the one that is there
    /// stays, and is set back when another approach than its own is flown.
    pub(super) fn hand_over(&self, around: &mut Around<'_>) {
        if let Some(minimum) = &self.set.minimum {
            around.minimum.take(minimum);
            around.minimum_of.set(self.approach());
        }
        if let Some(temperature) = self.set.temperature {
            around.plan.set_temperature(temperature);
        }
    }

    /// The boxes as the page shows them, where the altimeter shows zero at so many feet.
    pub(super) fn page_minimum(
        &self,
        plan: &FlightPlan,
        in_force: (&Minimum, &MinimumOf),
        zero_ft: i16,
    ) -> PageMinimum {
        let shown = self.minimum(in_force).shown();
        let temperature = self.set.temperature.unwrap_or(plan.temperature());
        let airport = self.airport.map(|found| found.waypoint.point());
        let air = airport.map(|airport| temperature.at(&airport));
        let compensated = Compensated {
            air,
            feet: air.and_then(|air| air.compensated_above(shown?.feet, zero_ft)),
        };
        let set = shown.map(|shown| MinimumAltitude {
            compensated: shown.compensated.map(|_| compensated),
            ..shown
        });
        PageMinimum { set, air }
    }
}
