// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Softkey presses and states on the flight display unit.

use avionics_base::readings::{AltimeterSetting, PressureUnit};
use avionics_base::time::Time;

use super::{Act, FlightUnit};
use crate::alerts_window::{self, Alerts};
use crate::bearings::{self, dme};
use crate::crew_window;
use crate::engine_strip::Counted;
use crate::flight_plan::held;
use crate::map::DETAIL_KEY;
use crate::navigation_source::Source;
use crate::nearest_window;
use crate::softkeys::levels::KeyState;
use crate::softkeys::{Key, Kind, SoftkeysError};
use crate::speed_references;
use crate::terrain::TER_KEY;
use crate::traffic::OVERLAY_KEY;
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
        let level = before.levels.open();
        counted.strip.press(&key, level, &mut counted.fuel);
        let open = self.levels.open();
        if self
            .transponder
            .press(&key, open, now, &mut counted.transponder)
        {
            self.levels.close(now);
        }
        counted.maps.on_flight.press(key.label);
        if press_overlays(key.label, counted) {
            return Ok(());
        }
        let instruments = &mut counted.instruments;
        instruments.wind.press(self.levels.open(), key.label);
        self.crew.press(key.label, &counted.crew.alerts);

        match key.label {
            INCHES_KEY => instruments.pressure = PressureUnit::Inches,
            HECTOPASCALS_KEY => instruments.pressure = PressureUnit::Hectopascals,
            STANDARD_KEY => {
                let standard = Act::SelectAltimeter(AltimeterSetting::Standard);
                let unit = instruments.pressure;
                let qfe = &mut counted.setup.qfe;
                instruments.altimeter.work(standard, unit, qfe);
                self.levels.close(now);
            }
            METERS_KEY => instruments.has_other_unit = !instruments.has_other_unit,
            SOURCE_KEY => instruments.courses.choose(),
            held::KEY => counted.plan.press(),
            DETAIL_KEY => counted.maps.flight.declutter(),
            label if self.press_dme(level, label, instruments) => {}
            label if bearings::KEYS.contains(&label) => instruments.bearings.press(label),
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
                self.close_other_windows();
                self.alerts.press(counted.utility.messages_mut());
            }
            speed_references::KEY => {
                self.alerts.close();
                self.close_other_windows();
                self.references.press();
            }
            _ => {}
        }
        Ok(())
    }

    /// Handles the DME info softkey and the shared ADF/DME tuning softkey.
    fn press_dme(
        &mut self,
        level: &str,
        label: &str,
        instruments: &mut crate::instruments::Instruments,
    ) -> bool {
        if level == dme::INFO_LEVEL && label == dme::INFO_KEY {
            instruments.dme.press_info();
            true
        } else if level == dme::TUNING_LEVEL && label == dme::TUNING_KEY {
            self.turn_dme(instruments.adf.is_installed());
            true
        } else {
            false
        }
    }

    /// Closes transient corner windows other than alerts and speed references.
    fn close_other_windows(&mut self) {
        self.plan.leave();
        self.key.close();
        self.nearest.close();
        self.backlight.close();
        self.dme.close();
    }

    /// Opens or closes the tuning window of the automatic direction finder and distance measuring equipment.
    fn turn_dme(&mut self, has_adf: bool) {
        let opens = !self.dme.is_open() && !self.shown.is_unusual;
        self.close_windows();
        if opens {
            self.transponder.release_knob();
            self.dme.open(has_adf);
        }
    }

    /// How a key stands.
    pub(super) fn state(&self, key: &Key<'_>, counted: &Counted) -> KeyState {
        let instruments = &counted.instruments;
        let chosen = |unit| {
            if instruments.pressure == unit {
                KeyState::On
            } else {
                KeyState::Ready
            }
        };
        if self.shown.is_unusual && unusual_attitude::DISABLED.contains(&key.label) {
            return KeyState::Unavailable;
        }
        if let Some(state) = self.transponder.state(key, &counted.transponder) {
            return state;
        }
        if let Some(state) = instruments.wind.state(self.levels.open(), key.label) {
            return state;
        }
        if let Some(state) = self.crew.state(key.label, &counted.crew.alerts) {
            return state;
        }
        if let Some(state) = counted.maps.on_flight.state(key.label) {
            return state;
        }
        if let Some(state) = counted.setup.map.weather.state(key.label) {
            return state;
        }
        if let Some(state) = counted.setup.map.svt.state(key.label) {
            return state;
        }
        let has_adf = instruments.adf.is_installed();
        if let Some(state) = instruments
            .dme
            .state(has_adf, self.levels.open(), key.label)
        {
            return state;
        }
        // Nothing that is an option is installed yet.
        if key.needs.is_some() {
            return KeyState::Missing;
        }
        if let Some(state) = counted.strip.state(key) {
            return state;
        }
        match (key.label, key.kind) {
            (INCHES_KEY, _) => chosen(PressureUnit::Inches),
            (HECTOPASCALS_KEY, _) => chosen(PressureUnit::Hectopascals),
            (METERS_KEY, _) if instruments.has_other_unit => KeyState::On,
            (STANDARD_KEY | SOURCE_KEY | METERS_KEY | speed_references::KEY, _)
            | (nearest_window::KEY | TER_KEY, _) => KeyState::Ready,
            (OVERLAY_KEY, _) if counted.setup.map.traffic.overlay_on => KeyState::On,
            (OVERLAY_KEY, _) => KeyState::Ready,
            (DETAIL_KEY, _) if self.room(counted).is_some() => KeyState::Ready,
            (label, _) if bearings::KEYS.contains(&label) => KeyState::Ready,
            (alerts_window::KEY, _) => Alerts::state(counted),
            (held::KEY, _) => counted.plan.key(instruments.source() == Source::Satellites),
            (_, Kind::Level(_)) => KeyState::Ready,
            _ => KeyState::Unavailable,
        }
    }
}

/// Handles weather, traffic, and terrain overlay softkeys shared on PFD map levels.
fn press_overlays(label: &str, counted: &mut Counted) -> bool {
    let map = &mut counted.setup.map;
    if map.weather.press(label) || map.svt.press(label) {
        return true;
    }
    match label {
        OVERLAY_KEY => map.traffic.overlay_on = !map.traffic.overlay_on,
        TER_KEY => map.terrain.overlay = map.terrain.overlay.next(),
        _ => return false,
    }
    true
}
