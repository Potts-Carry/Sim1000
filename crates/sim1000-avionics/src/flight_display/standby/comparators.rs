// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Sensor source selection and comparator annunciations for the standby instrument:
//! 02177-03a#s2-5-adahrs-sources, 02177-03a#s2-5-manually-switching-ahrs-or-adc-sensors,
//! 02177-03a#fig-2-56, 02177-03a#tab-2-5.

use avionics_base::earth::wrap_180;

/// Selectable attitude and heading sensor source. The unit never switches automatically.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AhrsSource {
    /// Built-in standby attitude sensor.
    #[default]
    Standby,
    /// Primary integrated attitude unit (`AHRS 1`).
    Ahrs1,
    /// Secondary integrated attitude unit (`AHRS 2`).
    Ahrs2,
}

impl AhrsSource {
    /// Label shown beside the field or at the top when using a reversionary sensor.
    #[must_use]
    pub const fn reversion_label(self) -> Option<&'static str> {
        match self {
            Self::Standby => None,
            Self::Ahrs1 => Some("AHRS1"),
            Self::Ahrs2 => Some("AHRS2"),
        }
    }
}

/// Selectable air data sensor source. The unit never switches automatically.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AdcSource {
    /// Built-in standby air data sensor.
    #[default]
    Standby,
    /// Primary integrated air data computer (`ADC 1`).
    Adc1,
    /// Secondary integrated air data computer (`ADC 2`).
    Adc2,
}

impl AdcSource {
    /// Label shown beside the field or at the top when using a reversionary sensor.
    #[must_use]
    pub const fn reversion_label(self) -> Option<&'static str> {
        match self {
            Self::Standby => None,
            Self::Adc1 => Some("ADC1"),
            Self::Adc2 => Some("ADC2"),
        }
    }
}

/// Comparator flag kind placed on the standby attitude display: 02177-03a#fig-2-56.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComparatorKind {
    /// `IAS` flag above the airspeed pointer.
    Airspeed,
    /// `ALT` flag above the altitude pointer.
    Altitude,
    /// `ATTITUDE` flag under the aircraft symbol.
    Attitude,
}

impl ComparatorKind {
    /// Text drawn inside the flag box.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Airspeed => "IAS",
            Self::Altitude => "ALT",
            Self::Attitude => "ATTITUDE",
        }
    }
}

/// State of a comparator flag: 02177-03a#tab-2-5.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FlagState {
    /// Hidden (sensors agree, or white no-compare dismissed after viewing message).
    #[default]
    Hidden,
    /// Black text on yellow background: sensors disagree (`MISCOMPARE`).
    Miscompare,
    /// Black text on white background: at least one sensor has no data (`NO COMPARE`).
    NoCompare,
}

/// Evaluated comparator flags for airspeed, altitude, and attitude.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Comparators {
    /// Airspeed flag (`IAS`).
    pub airspeed: FlagState,
    /// Altitude flag (`ALT`).
    pub altitude: FlagState,
    /// Attitude flag (`ATTITUDE`).
    pub attitude: FlagState,
    /// Whether white `NO COMPARE` flags were acknowledged by viewing their system message.
    dismissed: [bool; 3],
}

/// Miscompare thresholds. Basis: assumed standard tolerances.
const IAS_DIFF_KT: f64 = 10.0;
const ALT_DIFF_FT: f64 = 200.0;
const ATT_DIFF_DEG: f64 = 6.0;

impl Comparators {
    /// Recomputes comparator flags from standby vs. reference sensor values.
    ///
    /// Never clears yellow miscompare flags automatically while disagreement persists;
    /// white no-compare flags clear once acknowledged via [`Self::acknowledge_message`].
    pub fn evaluate(
        &mut self,
        ias_pair: (Option<f64>, Option<f64>),
        alt_pair: (Option<f64>, Option<f64>),
        pitch_pair: (Option<f64>, Option<f64>),
        bank_pair: (Option<f64>, Option<f64>),
    ) {
        self.airspeed = eval_scalar(ias_pair, IAS_DIFF_KT, &mut self.dismissed, 0);
        self.altitude = eval_scalar(alt_pair, ALT_DIFF_FT, &mut self.dismissed, 1);
        self.attitude = eval_attitude(pitch_pair, bank_pair, &mut self.dismissed, 2);
    }

    /// Dismisses a white `NO COMPARE` flag after its system message has been viewed (`SYS-397`).
    pub fn acknowledge_message(&mut self, kind: ComparatorKind) {
        let idx = index_of(kind);
        if let Some(flag) = self.dismissed.get_mut(idx) {
            *flag = true;
        }
        match kind {
            ComparatorKind::Airspeed if self.airspeed == FlagState::NoCompare => {
                self.airspeed = FlagState::Hidden;
            }
            ComparatorKind::Altitude if self.altitude == FlagState::NoCompare => {
                self.altitude = FlagState::Hidden;
            }
            ComparatorKind::Attitude if self.attitude == FlagState::NoCompare => {
                self.attitude = FlagState::Hidden;
            }
            _ => {}
        }
    }

    /// Returns the flag state for `kind`.
    #[must_use]
    pub const fn get(&self, kind: ComparatorKind) -> FlagState {
        match kind {
            ComparatorKind::Airspeed => self.airspeed,
            ComparatorKind::Altitude => self.altitude,
            ComparatorKind::Attitude => self.attitude,
        }
    }
}

const fn index_of(kind: ComparatorKind) -> usize {
    match kind {
        ComparatorKind::Airspeed => 0,
        ComparatorKind::Altitude => 1,
        ComparatorKind::Attitude => 2,
    }
}

fn eval_scalar(
    pair: (Option<f64>, Option<f64>),
    threshold: f64,
    dismissed: &mut [bool; 3],
    idx: usize,
) -> FlagState {
    match pair {
        (Some(a), Some(b)) if a.is_finite() && b.is_finite() => {
            if let Some(slot) = dismissed.get_mut(idx) {
                *slot = false;
            }
            if (a - b).abs() >= threshold {
                FlagState::Miscompare
            } else {
                FlagState::Hidden
            }
        }
        _ => {
            if dismissed.get(idx).copied().unwrap_or(false) {
                FlagState::Hidden
            } else {
                FlagState::NoCompare
            }
        }
    }
}

fn eval_attitude(
    pitch: (Option<f64>, Option<f64>),
    bank: (Option<f64>, Option<f64>),
    dismissed: &mut [bool; 3],
    idx: usize,
) -> FlagState {
    match (pitch, bank) {
        ((Some(p1), Some(p2)), (Some(b1), Some(b2)))
            if p1.is_finite() && p2.is_finite() && b1.is_finite() && b2.is_finite() =>
        {
            if let Some(slot) = dismissed.get_mut(idx) {
                *slot = false;
            }
            if (p1 - p2).abs() >= ATT_DIFF_DEG || wrap_180(b1 - b2).abs() >= ATT_DIFF_DEG {
                FlagState::Miscompare
            } else {
                FlagState::Hidden
            }
        }
        _ => {
            if dismissed.get(idx).copied().unwrap_or(false) {
                FlagState::Hidden
            } else {
                FlagState::NoCompare
            }
        }
    }
}
