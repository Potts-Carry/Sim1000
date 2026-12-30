// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Settings for the standalone standby attitude, airspeed, altitude, and heading instrument:
//! barometric units, backlighting, miscellaneous readout switches, and speed bugs.

use crate::speed_references::{OF_THE_172S, Reference, SPEEDS, first_speeds};

/// Unit of the barometric setting on the standby instrument: 02177-03a#s2-1-changing-the-baro-units.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BaroUnit {
    /// Inches of mercury.
    #[default]
    InHg,
    /// Hectopascals.
    Hpa,
    /// Millibars (numerically equal to hectopascals).
    Mb,
}

impl BaroUnit {
    /// Cycles through inches of mercury, hectopascals, and millibars when touching `BARO`.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::InHg => Self::Hpa,
            Self::Hpa => Self::Mb,
            Self::Mb => Self::InHg,
        }
    }

    /// Short display label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::InHg => "inHg",
            Self::Hpa => "hPa",
            Self::Mb => "mb",
        }
    }
}

/// Air temperature readout option under `Misc. Field`: 02177-03a#s2-2-adi-misc-fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TempKind {
    /// Deviation from the standard atmosphere.
    Isa,
    /// Outside air temperature.
    Oat,
    /// Total air temperature.
    Tat,
}

/// Wind display format option under `Misc. Field`: 02177-03a#s2-2-adi-misc-fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindFormat {
    /// Direction and speed arrow.
    DirectionSpeed,
    /// Headwind/tailwind and crosswind components.
    Components,
}

/// Optional readout fields toggled individually under `ADI Options > Misc. Field`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MiscFields {
    /// True airspeed (`TAS`).
    pub tas: bool,
    /// Ground speed (`GS`).
    pub gs: bool,
    /// Selected air temperature readout, if enabled.
    pub temperature: Option<TempKind>,
    /// Selected wind format, if enabled.
    pub wind: Option<WindFormat>,
}

/// Brightness state driven by the unit's own photocell, dimmer bus, and saved menu offset:
/// 02177-03b#s1-5-standby-adi-display-backlighting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Backlight {
    /// Saved offset percentage (`-100..=100`).
    pub saved_offset_pct: i8,
    /// Uncommitted offset while the Backlight menu is open.
    pub draft_offset_pct: i8,
    /// Latest ambient photocell fraction (`0..=100`).
    pub photocell_pct: u8,
    /// Latest dimmer bus fraction (`0..=100`).
    pub dimmer_pct: u8,
    /// True while the Backlight menu is open so `effective_pct` previews the draft offset.
    pub is_editing: bool,
}

impl Default for Backlight {
    fn default() -> Self {
        Self {
            saved_offset_pct: 0,
            draft_offset_pct: 0,
            photocell_pct: 100,
            dimmer_pct: 100,
            is_editing: false,
        }
    }
}

impl Backlight {
    /// Adjusts the uncommitted brightness offset while the menu is open.
    pub fn adjust(&mut self, delta: i8) {
        let next = i16::from(self.draft_offset_pct).saturating_add(i16::from(delta));
        self.draft_offset_pct = next.clamp(-100, 100) as i8;
    }

    /// Saves the draft offset when the crew chooses `Back`.
    pub fn save(&mut self) {
        self.saved_offset_pct = self.draft_offset_pct;
        self.is_editing = false;
    }

    /// Reverts the draft offset to the saved one when opening the menu.
    pub fn begin_edit(&mut self) {
        self.draft_offset_pct = self.saved_offset_pct;
        self.is_editing = true;
    }

    /// Effective screen brightness in percent (`5..=100`), previewing the draft while editing.
    #[must_use]
    pub fn effective_pct(&self) -> u8 {
        let base = i16::from(self.photocell_pct.min(self.dimmer_pct));
        let offset = if self.is_editing {
            self.draft_offset_pct
        } else {
            self.saved_offset_pct
        };
        let shifted = base.saturating_add(i16::from(offset));
        shifted.clamp(5, 100) as u8
    }
}

/// Configurable speed bugs for the standby airspeed tape:
/// 02177-03a#s2-1-vspeed-references, 02177-03a#s2-1-adjusting-vspeed-values-on-the-standby-adi.
///
/// Changes take effect at once and return to defaults on restart or `Restore Defaults`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpeedBugs {
    /// Individual speed bugs, matching `speed_references::OF_THE_172S`.
    pub items: [Reference; SPEEDS],
}

impl Default for SpeedBugs {
    fn default() -> Self {
        Self {
            items: first_speeds(),
        }
    }
}

impl SpeedBugs {
    /// Enables every speed bug (`All On`).
    pub fn all_on(&mut self) {
        for item in &mut self.items {
            item.is_on = true;
        }
    }

    /// Disables every speed bug (`All Off`).
    pub fn all_off(&mut self) {
        for item in &mut self.items {
            item.is_on = false;
        }
    }

    /// Toggles one bug by index.
    pub fn toggle(&mut self, index: usize) {
        if let Some(item) = self.items.get_mut(index) {
            item.is_on = !item.is_on;
        }
    }

    /// Sets one bug's speed in knots, clamped to `[20, 250]`, immediately saving it for this session.
    pub fn set_knots(&mut self, index: usize, knots: u16) {
        if let Some(item) = self.items.get_mut(index) {
            item.knots = knots.clamp(20, 250);
        }
    }

    /// Adjusts one bug's speed by knob detents.
    pub fn adjust_knots(&mut self, index: usize, clicks: i8) {
        if let Some(item) = self.items.get_mut(index) {
            let next = i32::from(item.knots).saturating_add(i32::from(clicks));
            item.knots = next.clamp(20, 250) as u16;
        }
    }

    /// Restores the aircraft default speeds and flags (`Restore Defaults`).
    pub fn restore_defaults(&mut self) {
        self.items = first_speeds();
    }

    /// Single-character marker for a bug at `index`.
    #[must_use]
    pub fn letter(index: usize) -> &'static str {
        OF_THE_172S.get(index).map_or("", |speed| speed.letter)
    }
}

/// Bank angle in degrees for a standard-rate turn (3 deg/s) at `tas_kt`: 02177-03a#fig-2-6.
///
/// Computed from `atan(v * omega / g)` using SI units (`1 kt = 0.514444 m/s`,
/// `omega = pi/60 rad/s`, `g = 9.80665 m/s^2`), clamped below 60°.
#[must_use]
pub fn standard_rate_bank_deg(tas_kt: f64) -> Option<f64> {
    if !tas_kt.is_finite() || tas_kt <= 0.0 {
        return None;
    }
    let v_mps = tas_kt * 0.514_444;
    let omega = core::f64::consts::PI / 60.0;
    let deg = libm::atan(v_mps * omega / 9.806_65).to_degrees();
    Some(deg.clamp(0.0, 60.0))
}
