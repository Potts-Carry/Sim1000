// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Standalone circular standby attitude, airspeed, altitude, and heading instrument:
//! `SYS-379` through `SYS-404`.
//!
//! Pure `#![no_std]` state machine that keeps its own selected altitude, selected heading,
//! speed bugs, backlighting, sensor choices, comparator flags, and backup battery state,
//! independent from the primary flight display.

pub mod battery;
pub mod comparators;
pub mod controls;
pub mod settings;

use core::time::Duration;

use avionics_base::readings::{AltimeterSetting, Attitude, Feet, Knots};

use self::battery::{BatterySign, BatteryStatus, PowerLostNotice, PowerState};
use self::comparators::{AdcSource, AhrsSource, Comparators};
use self::controls::{KnobFocus, StandbyAct, StandbyMenu, StandbyPage};
use self::settings::{Backlight, BaroUnit, MiscFields, SpeedBugs, standard_rate_bank_deg};

/// Inputs supplied each step to the standby instrument.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StandbyInput {
    /// Elapsed time since the previous step.
    pub dt: Duration,
    /// Attitude from the currently selected AHRS source (`None` pitch/bank when lost).
    pub attitude: Attitude,
    /// Reference pitch/bank pair from the cross-side sensor for comparator checks.
    pub ref_attitude: Option<(f64, f64)>,
    /// Indicated airspeed in knots from the selected ADC source.
    pub ias_kt: Option<f64>,
    /// Reference indicated airspeed in knots for comparator checks.
    pub ref_ias_kt: Option<f64>,
    /// True airspeed in knots (drives standard-rate turn pointers and optional `TAS` field).
    pub tas_kt: Option<f64>,
    /// Ground speed in knots (optional `GS` field).
    pub gs_kt: Option<f64>,
    /// Six-second airspeed trend in knots.
    pub trend_kt: Option<f64>,
    /// Barometric altitude in feet from the selected ADC source.
    pub altitude_ft: Option<f64>,
    /// Reference altitude in feet for comparator checks.
    pub ref_altitude_ft: Option<f64>,
    /// Altimeter baro setting.
    pub baro: AltimeterSetting,
    /// Heading in degrees from the selected AHRS source.
    pub heading_deg: Option<f64>,
    /// GPS ground track in degrees (fallback when heading is unavailable, `SYS-392`).
    pub gps_track_deg: Option<f64>,
    /// Outside air temperature in degrees Celsius.
    pub oat_c: Option<f64>,
    /// ISA deviation in degrees Celsius.
    pub isa_dev_c: Option<f64>,
    /// Total air temperature in degrees Celsius.
    pub tat_c: Option<f64>,
    /// Wind direction (from, degrees) and speed (knots).
    pub wind: Option<(f64, f64)>,
    /// Whether external aircraft power is available.
    pub has_external_power: bool,
    /// Whether the aircraft is on the ground.
    pub is_on_ground: bool,
    /// Backup battery telemetry.
    pub battery: BatteryStatus,
    /// Ambient photocell brightness percentage (`0..=100`).
    pub photocell_pct: u8,
    /// Dimmer bus brightness percentage (`0..=100`).
    pub dimmer_pct: u8,
}

/// Snapshot produced by [`StandbyUnit::shown`] for rendering.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StandbyShown {
    /// Active page.
    pub page: StandbyPage,
    /// Active menu overlay.
    pub menu: StandbyMenu,
    /// Power state.
    pub power: PowerState,
    /// Optional power-loss notice banner.
    pub power_lost: Option<PowerLostNotice>,
    /// Attitude reading.
    pub attitude: Attitude,
    /// Indicated airspeed in knots.
    pub ias_kt: Option<f64>,
    /// Six-second airspeed trend in knots.
    pub trend_kt: Option<f64>,
    /// True airspeed in knots.
    pub tas_kt: Option<f64>,
    /// Ground speed in knots.
    pub gs_kt: Option<f64>,
    /// Standard-rate turn bank angle in degrees (left & right wing symbols).
    pub std_rate_bank_deg: Option<f64>,
    /// Barometric altitude in feet.
    pub altitude_ft: Option<f64>,
    /// Standby's own selected altitude in feet (never synced to primary deck).
    pub selected_altitude_ft: i32,
    /// Standby's own selected heading in degrees `1..=360` (never synced to primary deck).
    pub selected_heading_deg: u16,
    /// Baro setting.
    pub baro: AltimeterSetting,
    /// Display unit for the baro setting.
    pub baro_unit: BaroUnit,
    /// Heading in degrees (`None` falls back to `gps_track_deg`).
    pub heading_deg: Option<f64>,
    /// GPS ground track fallback in degrees.
    pub gps_track_deg: Option<f64>,
    /// Speed bugs on the airspeed tape.
    pub bugs: SpeedBugs,
    /// Enabled optional readout fields.
    pub misc: MiscFields,
    /// Optional temperature values `(oat, isa_dev, tat)` in °C.
    pub temps_c: (Option<f64>, Option<f64>, Option<f64>),
    /// Optional wind `(from_deg, speed_kt)`.
    pub wind: Option<(f64, f64)>,
    /// Active AHRS source.
    pub ahrs: AhrsSource,
    /// Active ADC source.
    pub adc: AdcSource,
    /// Comparator flags.
    pub comparators: Comparators,
    /// Battery telemetry.
    pub battery: BatteryStatus,
    /// Upper-left battery icon state.
    pub battery_sign: BatterySign,
    /// Backlight state.
    pub backlight: Backlight,
    /// Active inner-knob edit target.
    pub focus: Option<KnobFocus>,
}

/// Complete state machine for the standalone standby instrument.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StandbyUnit {
    page: StandbyPage,
    menu: StandbyMenu,
    power: PowerState,
    stay_on: bool,
    backlight: Backlight,
    bugs: SpeedBugs,
    selected_altitude_ft: i32,
    selected_heading_deg: u16,
    baro_unit: BaroUnit,
    misc: MiscFields,
    ahrs: AhrsSource,
    adc: AdcSource,
    comparators: Comparators,
    focus: Option<KnobFocus>,
    last: StandbyInput,
}

impl Default for StandbyUnit {
    fn default() -> Self {
        Self::new()
    }
}

impl StandbyUnit {
    /// Creates a new standby instrument powered on with default speed bugs and settings.
    #[must_use]
    pub fn new() -> Self {
        Self {
            page: StandbyPage::Attitude,
            menu: StandbyMenu::Closed,
            power: PowerState::On,
            stay_on: false,
            backlight: Backlight::default(),
            bugs: SpeedBugs::default(),
            selected_altitude_ft: 3_000,
            selected_heading_deg: 360,
            baro_unit: BaroUnit::InHg,
            misc: MiscFields::default(),
            ahrs: AhrsSource::Standby,
            adc: AdcSource::Standby,
            comparators: Comparators::default(),
            focus: None,
            last: StandbyInput::default(),
        }
    }

    /// Simulates a unit restart: speed bugs reset to defaults while saved backlight offset stays.
    pub fn restart(&mut self) {
        self.bugs.restore_defaults();
        self.menu = StandbyMenu::Closed;
        self.power = PowerState::On;
        self.stay_on = false;
        self.focus = None;
    }

    /// Updates sensors, comparators, backlighting, and battery power-loss state for one step.
    pub fn step(&mut self, input: StandbyInput) {
        self.backlight.photocell_pct = input.photocell_pct.min(100);
        self.backlight.dimmer_pct = input.dimmer_pct.min(100);
        if input.has_external_power {
            self.stay_on = false;
        }
        self.power.step(
            input.dt,
            input.has_external_power,
            input.is_on_ground,
            self.stay_on,
        );
        let pitch_pair = (
            input.attitude.pitch.valid().map(|p| p.0),
            input.ref_attitude.map(|(p, _)| p),
        );
        let bank_pair = (
            input.attitude.bank.valid().map(|b| b.0),
            input.ref_attitude.map(|(_, b)| b),
        );
        self.comparators.evaluate(
            (input.ias_kt, input.ref_ias_kt),
            (input.altitude_ft, input.ref_altitude_ft),
            pitch_pair,
            bank_pair,
        );
        self.last = input;
    }

    /// Applies one crew action on the touchscreen or knob.
    pub fn act(&mut self, action: StandbyAct) {
        if let StandbyAct::TouchKnobWhileOff { held } = action {
            if self.power.can_power_on(self.last.has_external_power, held) {
                self.restart();
            }
            return;
        }
        if self.power == PowerState::Off {
            return;
        }
        self.act_while_on(action);
    }

    fn act_while_on(&mut self, action: StandbyAct) {
        match action {
            StandbyAct::SetPage(page) => self.page = page,
            StandbyAct::OpenMenu(menu) => {
                if menu == StandbyMenu::Backlight {
                    self.backlight.begin_edit();
                }
                self.menu = menu;
            }
            StandbyAct::Back => {
                if self.menu == StandbyMenu::Backlight {
                    self.backlight.save();
                }
                self.menu = match self.menu {
                    StandbyMenu::Airspeeds | StandbyMenu::MiscFields | StandbyMenu::Sensors => {
                        StandbyMenu::Options
                    }
                    StandbyMenu::Units
                    | StandbyMenu::Battery
                    | StandbyMenu::Info
                    | StandbyMenu::ExternalLrus => StandbyMenu::System,
                    StandbyMenu::Options | StandbyMenu::System | StandbyMenu::Backlight => {
                        StandbyMenu::Root
                    }
                    StandbyMenu::Root | StandbyMenu::Closed => StandbyMenu::Closed,
                };
            }
            StandbyAct::BacklightStep(delta) => self.backlight.adjust(delta),
            StandbyAct::SelectAltitude => self.focus = Some(KnobFocus::Altitude),
            StandbyAct::SyncAltitude => self.sync_altitude(),
            StandbyAct::SelectHeading => self.focus = Some(KnobFocus::Heading),
            StandbyAct::SyncHeading => self.sync_heading(),
            StandbyAct::InnerKnob(clicks) => self.turn_inner(clicks),
            StandbyAct::CycleBaroUnit => self.baro_unit = self.baro_unit.next(),
            StandbyAct::SpeedsAllOn => self.bugs.all_on(),
            StandbyAct::SpeedsAllOff => self.bugs.all_off(),
            StandbyAct::SpeedsRestoreDefaults => self.bugs.restore_defaults(),
            StandbyAct::SpeedToggle(index) => self.bugs.toggle(index),
            StandbyAct::SpeedSet { index, knots } => self.bugs.set_knots(index, knots),
            StandbyAct::ToggleTas => self.misc.tas = !self.misc.tas,
            StandbyAct::ToggleGs => self.misc.gs = !self.misc.gs,
            StandbyAct::SetTempField(kind) => self.misc.temperature = kind,
            StandbyAct::SetWindField(fmt) => self.misc.wind = fmt,
            StandbyAct::SelectAhrs(src) => self.ahrs = src,
            StandbyAct::SelectAdc(src) => self.adc = src,
            StandbyAct::AcknowledgeComparator(kind) => self.comparators.acknowledge_message(kind),
            StandbyAct::StayOn => {
                if !self.last.has_external_power {
                    self.stay_on = true;
                    self.power = PowerState::OnBattery { stay_on: true };
                }
            }
            StandbyAct::PowerOff => {
                self.power = PowerState::Off;
                self.menu = StandbyMenu::Closed;
            }
            StandbyAct::TouchKnobWhileOff { .. } => {}
        }
    }

    fn turn_inner(&mut self, clicks: i8) {
        if self.menu == StandbyMenu::Backlight {
            self.backlight.adjust(clicks);
            return;
        }
        match self.focus {
            Some(KnobFocus::Altitude) => {
                let step = i32::from(clicks).saturating_mul(100);
                self.selected_altitude_ft = self
                    .selected_altitude_ft
                    .saturating_add(step)
                    .clamp(-1_000, 50_000);
            }
            Some(KnobFocus::Heading) => {
                let next = i32::from(self.selected_heading_deg)
                    .saturating_add(i32::from(clicks))
                    .saturating_sub(1)
                    .rem_euclid(360)
                    .saturating_add(1);
                self.selected_heading_deg = next as u16;
            }
            None => {}
        }
    }

    fn sync_altitude(&mut self) {
        if let Some(alt) = self.last.altitude_ft.filter(|v| v.is_finite()) {
            self.selected_altitude_ft = (libm::round(alt / 100.0) * 100.0) as i32;
        }
    }

    fn sync_heading(&mut self) {
        // On the attitude page only the field hold syncs; on HSI the HDG button also calls this.
        let src = self.last.heading_deg.or(self.last.gps_track_deg);
        if let Some(deg) = src.filter(|v| v.is_finite()) {
            let rounded = libm::round(deg) as i32;
            let wrapped = rounded.saturating_sub(1).rem_euclid(360).saturating_add(1);
            self.selected_heading_deg = wrapped as u16;
        }
    }

    /// Snapshot of everything drawn on the standby screen.
    #[must_use]
    pub fn shown(&self) -> StandbyShown {
        StandbyShown {
            page: self.page,
            menu: self.menu,
            power: self.power,
            power_lost: self.power.power_lost_banner(),
            attitude: self.last.attitude,
            ias_kt: self.last.ias_kt,
            trend_kt: self.last.trend_kt,
            tas_kt: self.last.tas_kt,
            gs_kt: self.last.gs_kt,
            std_rate_bank_deg: self.last.tas_kt.and_then(standard_rate_bank_deg),
            altitude_ft: self.last.altitude_ft,
            selected_altitude_ft: self.selected_altitude_ft,
            selected_heading_deg: self.selected_heading_deg,
            baro: self.last.baro,
            baro_unit: self.baro_unit,
            heading_deg: self.last.heading_deg,
            gps_track_deg: self.last.gps_track_deg,
            bugs: self.bugs,
            misc: self.misc,
            temps_c: (self.last.oat_c, self.last.isa_dev_c, self.last.tat_c),
            wind: self.last.wind,
            ahrs: self.ahrs,
            adc: self.adc,
            comparators: self.comparators,
            battery: self.last.battery,
            battery_sign: self.last.battery.sign(self.last.has_external_power),
            backlight: self.backlight,
            focus: self.focus,
        }
    }

    /// Selected altitude in feet (convenience helper for callers checking independence).
    #[must_use]
    pub const fn selected_altitude(&self) -> Feet {
        Feet(self.selected_altitude_ft as f64)
    }

    /// Effective airspeed display value in knots.
    #[must_use]
    pub const fn airspeed(&self) -> Option<Knots> {
        match self.last.ias_kt {
            Some(kt) => Some(Knots(kt)),
            None => None,
        }
    }
}

#[cfg(test)]
mod tests;
