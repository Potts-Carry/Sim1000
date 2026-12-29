// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The altitude above the sea, by which a leg of the plan ends.
//!
//! Where the altimeter shows heights above a field, the elevation of the field is added to what it shows. The
//! two belong together, and the crew cannot change them at once: it turns the setting click by click to the
//! pressure at the field, and with the first click the elevation counts already. The sum is an altitude only
//! when the last click is done. So what is another elevation counts after it has stood with its setting for a
//! while. Until then the altitude goes by the setting and the elevation before.

use core::time::Duration;

use avionics_base::readings::{Feet, Readings, UnitKind};
use avionics_base::time::Time;

use super::Deck;
use crate::transition_alert::By;
use crate::unit;

/// So long an elevation stands with one setting before it counts. Basis: assumed, requirement PFD-276.
const STANDS: Duration = Duration::from_secs(5);

/// By what the altitude goes.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Reference {
    /// What the crew has set, and since when.
    set: Option<(By, Time)>,
    /// What counts.
    counts: Option<By>,
}

impl Reference {
    /// What counts at `now`, when the altimeter is `set` so.
    fn step(&mut self, now: Time, set: By) -> By {
        let (_, since) = *self
            .set
            .insert(self.set.filter(|(is, _)| *is == set).unwrap_or((set, now)));
        let has_stood = now.since(since).is_some_and(|stood| stood >= STANDS);
        let before = self
            .counts
            .filter(|counts| counts.zero_ft != set.zero_ft && !has_stood);
        *self.counts.insert(before.unwrap_or(set))
    }
}

impl Deck {
    /// The altitude above the sea: what the `flight` display has shown last, if that has power, so that no leg
    /// ends by an altitude the crew has not seen there. While it is dark, or shows a height to which no elevation
    /// counts yet, the altitude comes from the air data.
    pub(super) fn altitude_above_sea(
        &mut self,
        now: Time,
        readings: &Readings<'_>,
        flight: bool,
    ) -> Option<Feet> {
        let setting = self.altimeter.setting();
        let zero_ft = self.counted.setup.qfe.zero_ft(setting);
        let set = By { setting, zero_ft };
        let counts = self.reference.step(now, set);
        let shown = if flight && counts == set {
            self.flight.unit.as_ref()?.shown().altitude
        } else {
            let air = unit::told(readings.air, UnitKind::AirData, 1, now);
            unit::altitude(air.pressure_altitude, counts.setting)
        };
        let zero_ft = f64::from(counts.zero_ft);
        shown.valid().map(|shown| Feet(shown.0 + zero_ft))
    }
}
