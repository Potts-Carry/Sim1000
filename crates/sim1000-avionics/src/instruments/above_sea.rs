// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The altitude above the sea, by which a leg of the plan ends.
//!
//! Where the altimeter shows heights above a field, the elevation of the field is added to what it shows. The
//! two belong together, and the crew cannot change them at once: it turns the setting click by click to the
//! pressure at the field, and with the first click the elevation counts already. The sum is an altitude only
//! when the last click is done. So what is another elevation counts after it has stood with its setting for a
//! while. Until then the altitude goes by the setting and the elevation before. If the crew pauses while the
//! setting is still far from the pressure at the field, the two do not belong together: they would mean a pressure
//! at the sea that no altimeter can be set to. Such a pair does not count however long it stands.

use core::time::Duration;

use avionics_base::laws;
use avionics_base::readings::{AltimeterSetting, Feet, Readings, UnitKind};
use avionics_base::time::Time;

use crate::engine_strip::Counted;
use crate::transition_alert::By;
use crate::unit;

/// So long an elevation stands with one setting before it counts. Basis: assumed, requirement PFD-276.
const STANDS: Duration = Duration::from_secs(5);

/// The lowest and the highest pressure to which the altimeter can be set, in hundredths of an inch.
const PRESSURES: [u16; 2] = [2_600, 3_200];

/// How high the altimeter shows a pressure altitude of zero.
fn at_zero(setting: AltimeterSetting) -> Option<f64> {
    laws::altitude(Feet(0.0), setting).map(|altitude| altitude.0)
}

/// Whether the altimeter can show the altitude above the sea that this setting and its elevation make.
fn can_be(set: By) -> bool {
    let limits =
        PRESSURES.map(|hundredths| at_zero(AltimeterSetting::InchesOfMercury { hundredths }));
    let ([Some(low), Some(high)], Some(zero)) = (limits, at_zero(set.setting)) else {
        return false;
    };
    (low..=high).contains(&(zero + f64::from(set.zero_ft)))
}

/// By what the altitude goes.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Reference {
    /// What the crew has set, and since when.
    set: Option<(By, Time)>,
    /// What counts.
    counts: Option<By>,
}

impl Reference {
    /// The clock is set, so that the time since when the setting stands is not known.
    pub(super) const fn hear_clock_set(&mut self) {
        self.set = None;
    }

    /// Goes on to `now`, when the altimeter is `set` so.
    fn step(&mut self, now: Time, set: By) {
        let (_, since) = *self
            .set
            .insert(self.set.filter(|(is, _)| *is == set).unwrap_or((set, now)));
        let has_stood = now.since(since).is_some_and(|stood| stood >= STANDS);
        let is_same = self
            .counts
            .is_none_or(|counts| counts.zero_ft == set.zero_ft);
        if (is_same || has_stood) && can_be(set) {
            self.counts = Some(set);
        }
    }
}

/// What turns an altitude by the standard pressure into one above the sea as the altimeter shows it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Sea(Option<By>);

impl Sea {
    /// So high the altimeter shows this pressure altitude, in feet above the sea. None before anything is set.
    pub(crate) fn above(self, pressure_ft: f64) -> Option<f64> {
        let by = self.0?;
        let altitude = laws::altitude(Feet(pressure_ft), by.setting)?;
        Some(altitude.0 + f64::from(by.zero_ft))
    }
}

impl Counted {
    /// How far what the altimeter shows lies above the altitude above the sea, for an aircraft at this pressure altitude,
    /// feet. While the crew is still turning the setting to that of a field, the two come apart click by click.
    pub(crate) fn shown_above_sea_ft(&self, pressure: Option<Feet>) -> f64 {
        let set = self.set_by();
        let counts = self.instruments.reference.counts.unwrap_or(set);
        let zero_ft = f64::from(counts.zero_ft);
        if counts.zero_ft == set.zero_ft {
            return -zero_ft;
        }
        let by = |setting| laws::altitude(pressure?, setting);
        let apart = by(set.setting).zip(by(counts.setting));
        apart.map_or(0.0, |(shown, counts)| shown.0 - counts.0) - zero_ft
    }

    /// By what a flight level is told in feet now, the same as for the altitude.
    pub(crate) const fn sea(&self) -> Sea {
        Sea(self.instruments.reference.counts)
    }

    /// What the altimeter is set to.
    fn set_by(&self) -> By {
        let setting = self.instruments.altimeter.setting();
        let zero_ft = self.setup.qfe.zero_ft(setting);
        By { setting, zero_ft }
    }

    /// Goes on with what the altitude above the sea goes by, once a step.
    pub(crate) fn refer_to_the_sea(&mut self, now: Time) {
        let set = self.set_by();
        self.instruments.reference.step(now, set);
    }

    /// The altitude above the sea: what the last step has shown, so that no leg ends by an altitude the crew has
    /// not seen. While what is shown is a height to which no elevation counts yet, the altitude comes from the air
    /// data.
    pub(crate) fn altitude_above_sea(&self, now: Time, readings: &Readings<'_>) -> Option<Feet> {
        let counts = self.instruments.reference.counts?;
        let shown = if counts == self.set_by() {
            self.instruments.altitude
        } else {
            let air = unit::told(readings.air, UnitKind::AirData, 1, now);
            unit::altitude(air.pressure_altitude, counts.setting)
        };
        let zero_ft = f64::from(counts.zero_ft);
        shown.valid().map(|shown| Feet(shown.0 + zero_ft))
    }
}
