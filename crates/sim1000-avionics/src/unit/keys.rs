// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Softkey presses and states on the flight display unit.

use avionics_base::readings::{AltimeterSetting, PressureUnit};
use avionics_base::time::Time;

use super::{Act, FlightUnit};
use crate::alerts_window::{self, Alerts};
use crate::bearings;
use crate::crew_window;
use crate::engine_strip::Counted;
use crate::flight_plan::held;
use crate::navigation_source::Source;
use crate::nearest_window;
use crate::softkeys::levels::KeyState;
use crate::softkeys::{Key, Kind, SoftkeysError};
use crate::speed_references;
use crate::unusual_attitude;

const METERS_KEY: &str = "Meters";
const INCHES_KEY: &str = "IN";
const HECTOPASCALS_KEY: &str = "HPA";
const STANDARD_KEY: &str = "STD Baro";
const SOURCE_KEY: &str = "CDI";

impl FlightUnit {
    pub(super) fn press(
        &mut self,
        slot: u8,
        now: Time,
        counted: &mut Counted,
    ) -> Result<(), SoftkeysError> {
        let before = *self;
        let Some(key) = self
            .levels
            .press(slot, now, |key| before.state(key, counted))?
        else {
            return Ok(());
        };
        if self.transponder.press(&key, self.levels.open(), now) {
            self.levels.close(now);
        }
        self.wind.press(self.levels.open(), key.label);
        self.crew.press(key.label, &counted.crew.alerts);
        match key.label {
            INCHES_KEY => self.choose(PressureUnit::Inches),
            HECTOPASCALS_KEY => self.choose(PressureUnit::Hectopascals),
            STANDARD_KEY => {
                let standard = Act::SelectAltimeter(AltimeterSetting::Standard);
                let qfe = &mut counted.setup.qfe;
                self.altimeter.work(standard, self.pressure, qfe);
                self.show_setting();
                self.levels.close(now);
            }
            METERS_KEY => {
                let shown = &mut self.shown.settings;
                shown.has_other_unit = !shown.has_other_unit;
            }
            SOURCE_KEY => self.courses.choose(),
            held::KEY => counted.plan.press(),
            label if bearings::KEYS.contains(&label) => self.bearings.press(label),
            alerts_window::KEY if crew_window::acknowledge(&mut counted.crew.alerts) => {}
            nearest_window::KEY => {
                let opens = !self.nearest.is_open();
                self.close_windows();
                if opens {
                    self.nearest.open();
                }
            }
            alerts_window::KEY => {
                if !self.alerts.is_open() {
                    self.transponder.release_knob();
                }
                self.references.close();
                self.plan.leave();
                self.direct.close();
                self.nearest.close();
                self.alerts.press(counted.utility.messages_mut());
            }
            speed_references::KEY => {
                self.alerts.close();
                self.plan.leave();
                self.direct.close();
                self.nearest.close();
                self.references.press();
            }
            _ => {}
        }
        Ok(())
    }

    /// How a key stands.
    pub(super) fn state(&self, key: &Key<'_>, counted: &Counted) -> KeyState {
        let chosen = |unit| {
            if self.pressure == unit {
                KeyState::On
            } else {
                KeyState::Ready
            }
        };
        if self.shown.is_unusual && unusual_attitude::DISABLED.contains(&key.label) {
            return KeyState::Unavailable;
        }
        if let Some(state) = self.transponder.state(key) {
            return state;
        }
        if let Some(state) = self.wind.state(self.levels.open(), key.label) {
            return state;
        }
        if let Some(state) = self.crew.state(key.label, &counted.crew.alerts) {
            return state;
        }
        match (key.label, key.kind) {
            // Nothing that is an option is installed yet.
            _ if key.needs.is_some() => KeyState::Missing,
            (INCHES_KEY, _) => chosen(PressureUnit::Inches),
            (HECTOPASCALS_KEY, _) => chosen(PressureUnit::Hectopascals),
            (METERS_KEY, _) if self.shown.settings.has_other_unit => KeyState::On,
            (STANDARD_KEY | SOURCE_KEY | METERS_KEY | speed_references::KEY, _)
            | (nearest_window::KEY, _) => KeyState::Ready,
            (label, _) if bearings::KEYS.contains(&label) => KeyState::Ready,
            (alerts_window::KEY, _) => Alerts::state(counted),
            (held::KEY, _) => counted.plan.key(self.source() == Source::Satellites),
            (_, Kind::Level(_)) => KeyState::Ready,
            _ => KeyState::Unavailable,
        }
    }
}
