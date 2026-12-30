// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The automatic direction finder: its tuning state, receiver mode, volume, and shared tuning window types.
//!
//! Uses whole-kilohertz channels from [`avionics_base::tuning::ADF_KHZ`] (`190..=1750` kHz).

use avionics_base::earth::wrap_360;
use avionics_base::memory::Ident;
use avionics_base::readings::{Kilohertz, Readings, Unit, UnitKind};
use avionics_base::time::Time;
use avionics_base::tuning::{ADF_KHZ, Tune, is_adf_channel};

use crate::tuning::whole;
use crate::unit::{has_broken, told};

/// The heading of the tuning window while only this receiver is installed.
pub const TITLE_ALONE: &str = "ADF Tuning";
/// The heading of the tuning window while both this receiver and the distance measuring equipment are installed.
pub const TITLE_BOTH: &str = "ADF/DME Tuning";
/// What the tuning softkey reads while only this receiver is installed.
pub(crate) const KEY_ALONE: &str = "ADF";
/// Default volume percentage on power-up (02177-03b#s4-3-selecting-an-adf-receiver-mode).
pub const DEFAULT_VOLUME_PCT: u8 = 50;
/// Step size per small-knob click on the volume field.
const VOLUME_STEP: i16 = 5;
/// Number of integer digit positions in the standby frequency (`0000`..`1750`).
pub(crate) const DIGITS: u8 = 4;

/// Operating mode of the automatic direction finder receiver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AdfMode {
    /// Antenna mode for listening without a bearing pointer.
    Ant,
    /// Bearing pointer toward the received beacon.
    #[default]
    Adf,
    /// Bearing pointer with beat-frequency oscillator tone.
    AdfBfo,
    /// Antenna mode with beat-frequency oscillator tone.
    AntBfo,
}

impl AdfMode {
    /// Every mode in the order shown in the tuning window.
    pub const ALL: [Self; 4] = [Self::Ant, Self::Adf, Self::AdfBfo, Self::AntBfo];

    /// What is written for this mode.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Ant => "ANT",
            Self::Adf => "ADF",
            Self::AdfBfo => "ADF/BFO",
            Self::AntBfo => "ANT/BFO",
        }
    }

    /// Whether this mode drives a bearing pointer.
    #[must_use]
    pub const fn shows_bearing(self) -> bool {
        matches!(self, Self::Adf | Self::AdfBfo)
    }

    /// The mode `clicks` away, stopping at both ends.
    #[must_use]
    pub const fn stepped(self, clicks: i8) -> Self {
        let now = match self {
            Self::Ant => 0_i8,
            Self::Adf => 1_i8,
            Self::AdfBfo => 2_i8,
            Self::AntBfo => 3_i8,
        };
        let next = now.saturating_add(clicks);
        if next <= 0 {
            Self::Ant
        } else if next == 1 {
            Self::Adf
        } else if next == 2 {
            Self::AdfBfo
        } else {
            Self::AntBfo
        }
    }
}

/// Which field the cursor stands on inside the tuning window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TuningField {
    /// Standby ADF frequency field.
    #[default]
    Standby,
    /// ADF receiver mode field.
    Mode,
    /// ADF receiver volume field.
    Volume,
    /// DME pairing mode field.
    DmeMode,
}

impl TuningField {
    /// Moves the cursor `clicks` fields among the fields available for the installed equipment.
    #[must_use]
    pub fn stepped(self, clicks: i8, has_adf: bool, has_dme: bool) -> Self {
        let all = [Self::Standby, Self::Mode, Self::Volume, Self::DmeMode];
        let mut available = [Self::DmeMode; 4];
        let mut count = 0_usize;
        for field in all {
            let keep = match field {
                Self::DmeMode => has_dme,
                _ => has_adf,
            };
            if keep && let Some(slot) = available.get_mut(count) {
                *slot = field;
                count = count.wrapping_add(1);
            }
        }
        if count == 0 {
            return self;
        }
        let mut current = 0_i16;
        for (idx, item) in available.iter().take(count).enumerate() {
            if *item == self {
                current = idx as i16;
            }
        }
        let last = count.saturating_sub(1) as i16;
        let next = current.saturating_add(i16::from(clicks)).clamp(0, last) as usize;
        available.get(next).copied().unwrap_or(self)
    }
}

/// What the ADF section of the tuning window shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdfWindow {
    /// Active frequency reported by the receiver, in whole kilohertz.
    pub active_khz: Option<u32>,
    /// Standby frequency in whole kilohertz.
    pub standby_khz: u32,
    /// Receiver operating mode.
    pub mode: AdfMode,
    /// Audio volume percentage (`0..=100`).
    pub volume_pct: u8,
    /// Active digit position (`0..4`) while entering a standby frequency.
    pub edit_digit: Option<u8>,
    /// Frequency being edited, in whole kilohertz.
    pub draft_khz: Option<u32>,
}

/// What the deck knows of the automatic direction finder.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Adf {
    installed: bool,
    reported_khz: Option<u32>,
    standby_khz: u32,
    mode: AdfMode,
    volume_pct: u8,
    is_heard: bool,
    letters: Option<Ident>,
    relative_bearing_deg: Option<f64>,
    want_khz: Option<u32>,
    asked: Option<u32>,
    pending: Option<u32>,
}

impl Default for Adf {
    fn default() -> Self {
        Self {
            installed: false,
            reported_khz: None,
            standby_khz: ADF_KHZ[0],
            mode: AdfMode::default(),
            volume_pct: DEFAULT_VOLUME_PCT,
            is_heard: false,
            letters: None,
            relative_bearing_deg: None,
            want_khz: None,
            asked: None,
            pending: None,
        }
    }
}

impl Adf {
    /// Whether the receiver has been heard from since power came on.
    pub(crate) const fn is_installed(&self) -> bool {
        self.installed
    }

    /// Reads the receiver message for this step and clears stale fields on fault or power off.
    pub(crate) fn hear(&mut self, now: Time, readings: &Readings<'_>) {
        self.pending = None;
        let seen = readings.adfs.iter().any(|message| {
            let unit = message.from().unit();
            unit.kind == UnitKind::Adf && unit.number == 1
        });
        if seen {
            self.installed = true;
        }
        if !self.installed {
            return;
        }
        let unit = told(readings.adfs, UnitKind::Adf, 1, now);
        let is_on = unit.is_on.known();
        if has_broken(readings, UnitKind::Adf, 1, now) || is_on == Some(false) {
            self.reported_khz = None;
            self.is_heard = false;
            self.letters = None;
            self.relative_bearing_deg = None;
            self.asked = None;
            return;
        }
        self.reported_khz = unit.khz.valid().map(whole);
        self.is_heard = unit.is_heard.known() == Some(true);
        self.letters = self.is_heard.then(|| unit.letters.known()).flatten();
        self.relative_bearing_deg = self
            .is_heard
            .then(|| unit.relative_bearing.valid().map(|b| wrap_360(b.0)))
            .flatten();
        if self.reported_khz == self.want_khz {
            self.want_khz = None;
            self.asked = None;
        } else if let Some(want) = self.want_khz
            && self.asked != Some(want)
        {
            self.asked = Some(want);
            self.pending = Some(want);
        }
    }

    /// What the last step asks of the receiver, if anything.
    pub(crate) fn ask(&self) -> Option<Tune> {
        self.pending.map(|khz| Tune {
            radio: Unit {
                kind: UnitKind::Adf,
                number: 1,
            },
            active: Some(Kilohertz(f64::from(khz))),
            standby: None,
        })
    }

    /// Forgets pending requests after an event.
    pub(crate) const fn forget(&mut self) {
        self.pending = None;
        self.asked = None;
    }

    /// Stores `khz` into standby if it lies inside [`ADF_KHZ`].
    pub(crate) const fn set_standby(&mut self, khz: u32) -> bool {
        if is_adf_channel(khz) {
            self.standby_khz = khz;
            true
        } else {
            false
        }
    }

    /// Clears the standby frequency to `0000.0` (CNS-105).
    pub(crate) const fn clear_standby(&mut self) {
        self.standby_khz = 0;
    }

    /// Transfers active and standby frequencies and asks the receiver for the new active channel.
    pub(crate) const fn swap(&mut self) {
        let next = self.standby_khz;
        if !is_adf_channel(next) {
            return;
        }
        if let Some(active) = self.reported_khz
            && is_adf_channel(active)
        {
            self.standby_khz = active;
        }
        self.want_khz = Some(next);
        self.asked = None;
    }

    /// Steps the receiver mode by `clicks`.
    pub(crate) const fn step_mode(&mut self, clicks: i8) {
        self.mode = self.mode.stepped(clicks);
    }

    /// Steps the receiver volume by `clicks * 5%`, clamped to `0..=100`.
    pub(crate) fn step_volume(&mut self, clicks: i8) {
        let delta = i16::from(clicks).saturating_mul(VOLUME_STEP);
        self.volume_pct = i16::from(self.volume_pct)
            .saturating_add(delta)
            .clamp(0, 100) as u8;
    }

    /// Current standby frequency in whole kilohertz.
    pub(crate) const fn standby_khz(&self) -> u32 {
        self.standby_khz
    }

    /// Bearing to the beacon relative to the nose, only in modes that show a bearing pointer.
    #[allow(dead_code)]
    pub(crate) const fn relative_bearing(&self) -> Option<f64> {
        if self.installed && self.is_heard && self.mode.shows_bearing() {
            self.relative_bearing_deg
        } else {
            None
        }
    }

    /// View of the ADF section for the tuning window.
    pub(crate) const fn window(&self, edit_digit: Option<u8>, draft_khz: Option<u32>) -> AdfWindow {
        AdfWindow {
            active_khz: self.reported_khz,
            standby_khz: self.standby_khz,
            mode: self.mode,
            volume_pct: self.volume_pct,
            edit_digit,
            draft_khz,
        }
    }
}

/// Replaces digit `pos` (`0` = thousands, `3` = ones) of `khz`, advancing it by `clicks`.
pub(crate) fn turn_digit(khz: u32, pos: u8, clicks: i8) -> u32 {
    let places = [1_000_u32, 100, 10, 1];
    let modulus = if pos == 0 { 2_i16 } else { 10_i16 };
    let place = places.get(usize::from(pos)).copied().unwrap_or(1);
    let current = (khz.checked_div(place).unwrap_or(0))
        .checked_rem(10)
        .unwrap_or(0);
    let digit = current as i16;
    let next = digit
        .saturating_add(i16::from(clicks))
        .checked_rem_euclid(modulus)
        .unwrap_or(0) as u32;
    khz.saturating_sub(current.saturating_mul(place))
        .saturating_add(next.saturating_mul(place))
}
