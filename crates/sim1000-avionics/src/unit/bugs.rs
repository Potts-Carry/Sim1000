// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew selects for the bugs of the compass and of the altitude tape.

use avionics_base::readings::{Bearing, Readings, UnitKind};
use avionics_base::time::Time;
use avionics_systems::selected::SelectedHeading;

use super::{FlightUnit, first};

impl FlightUnit {
    /// Makes the present heading the selected one. Without a heading that stays as it is.
    pub(super) fn take_heading(&mut self, now: Time, readings: &Readings<'_>) {
        let heading = first(readings.heading, UnitKind::Attitude, now).magnetic;
        let present = heading.valid().and_then(SelectedHeading::next_to);
        self.heading = present.unwrap_or(self.heading);
    }

    pub(super) fn select_heading(&mut self, degrees: u16) {
        // A whole turn is no direction of its own.
        let into = (degrees <= 360).then_some(degrees % 360);
        let heading = into.and_then(|degrees| SelectedHeading::next_to(Bearing(degrees.into())));
        self.heading = heading.unwrap_or(self.heading);
    }

    /// Turns the selected altitude. The first click is counted from the altitude that is shown.
    pub(super) fn turn_altitude(&mut self, clicks: i8, step: i32) {
        let altitude = self.shown.altitude.valid();
        let minimum = self.references.minimum.shown();
        let minimum = minimum.and_then(|minimum| minimum.told_at()).map(i32::from);
        let unit = self.shown.height_unit;
        self.selected.turn(clicks, step, unit, altitude, minimum);
    }
}
