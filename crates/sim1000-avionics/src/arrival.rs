// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! That the aircraft comes to the end of its flight: 02177-03b#s5-5-arrival-alerts.

use core::time::Duration;

use avionics_base::memory::Ident;
use avionics_plan::Here;

use crate::engine_strip::Counted;
use crate::flight_plan::FlightPlan;
use crate::flight_plan::reckoned::Whereabouts;
use crate::setup::ArrivalAlert;

/// For so long the box at the top says that the distance which the crew has set is reached. Basis: assumed,
/// requirement FPL-229.
const SAYS: Duration = Duration::from_secs(10);
/// So many seconds before the end it says so when the crew wants no alert.
const NEAR_S: f64 = 10.0;
const SECONDS: f64 = 3_600.0;

/// What the box at the top of the flight display says of the end of the flight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arrival {
    /// The distance that the crew has set is reached.
    Reached,
    /// The crew wants no alert, and the end is seconds away.
    Near,
}

/// The last waypoint of the flight, and how far that is.
#[derive(Debug, Clone, Copy, PartialEq)]
struct End {
    ident: Ident,
    nm: f64,
}

impl End {
    /// That of this plan with the aircraft `here`: of the landing, or behind that of the plan, or a waypoint
    /// outside the plan that is flown to.
    fn of(plan: &FlightPlan, here: Here) -> Option<Self> {
        let navigation = plan.navigation();
        let way = navigation.remaining(here).filter(|way| way.is_whole)?;
        let legs = navigation.plan().legs();
        let last = navigation.active_place().and_then(|now| {
            let landing = Some(navigation.plan().to_landing().end);
            let end = landing.filter(|end| *end > now).unwrap_or(legs.len());
            legs.get(end.checked_sub(1)?)
        });
        let last = last.or_else(|| Some(navigation.active()?.leg()))?;
        Some(Self {
            ident: last.ends_at()?.ident,
            nm: way.nm,
        })
    }
}

/// The waypoint at the end of the flight, once it is as near as the crew has set in this `alert`.
pub(crate) fn reached(plan: &FlightPlan, here: Here, alert: ArrivalAlert) -> Option<Ident> {
    let end = End::of(plan, here).filter(|_| alert.is_on)?;
    (end.nm <= alert.distance_nm()).then_some(end.ident)
}

impl Counted {
    /// What there is to say of the end of the flight with the aircraft where `ground` has it.
    pub(crate) fn arrival(&self, ground: &Whereabouts) -> Option<Arrival> {
        if self.setup.arrival.is_on {
            let since = self.utility.messages().system.arrived_for();
            return (since? < SAYS).then_some(Arrival::Reached);
        }
        let end = End::of(&self.plan, ground.here())?;
        let speed = ground.ground_speed.valid()?;
        (end.nm * SECONDS <= speed.0 * NEAR_S && speed.0 > 0.0).then_some(Arrival::Near)
    }
}
