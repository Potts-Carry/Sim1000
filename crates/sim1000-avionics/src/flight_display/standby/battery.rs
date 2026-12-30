// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Backup battery, power-loss handling, and battery status symbology for the standby instrument:
//! 02177-03a#s2-5-backup-battery, 02177-03a#fig-2-57, 02177-03a#tab-2-6,
//! 02177-03a#s2-5-turning-off-the-standby-adi-when-the-backup-battery-is.

use core::time::Duration;

/// Countdown duration before automatic shutdown after losing external power on the ground.
/// Basis: assumed default; the guide shows a live countdown without fixing one value.
pub const GROUND_SHUTDOWN: Duration = Duration::from_secs(30);

/// Hold window on the inner knob required to power on when running on backup battery alone:
/// 5 to 9 seconds (`SYS-404`).
pub const BATTERY_ON_MIN: Duration = Duration::from_secs(5);
/// Upper bound of the battery-only power-on hold window.
pub const BATTERY_ON_MAX: Duration = Duration::from_secs(9);

/// Colour tone for the upper-left battery status sign: 02177-03a#tab-2-6.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatteryTone {
    /// 60 minutes or more of remaining backup time.
    Green,
    /// Between 15 and 60 minutes remaining.
    Yellow,
    /// Less than 15 minutes remaining.
    Red,
}

impl BatteryTone {
    /// Classifies remaining backup time into green (>= 60 min), yellow (15..60), or red (< 15).
    #[must_use]
    pub const fn of_minutes(minutes: u16) -> Self {
        if minutes >= 60 {
            Self::Green
        } else if minutes >= 15 {
            Self::Yellow
        } else {
            Self::Red
        }
    }
}

/// Battery icon drawn at the upper left of the attitude page: 02177-03a#tab-2-6.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BatterySign {
    /// Normal external power with full healthy battery.
    #[default]
    Hidden,
    /// Running on backup battery with remaining-time colour tone.
    OnBattery(BatteryTone),
    /// Charging with a lightning bolt inside the icon.
    Charging(BatteryTone),
    /// Battery fault: yellow icon with an X cross.
    Fault,
}

/// Readings shown on the `System > Battery` status page: 02177-03a#fig-2-57.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BatteryStatus {
    /// Remaining charge percentage (`0.0..=100.0`).
    pub charge_pct: f32,
    /// True when fully charged (`Time To Full: Fully Charged`).
    pub is_full: bool,
    /// Minutes until full when charging; `None` when full or discharging.
    pub minutes_to_full: Option<u16>,
    /// Minimum guaranteed backup time in minutes.
    pub min_backup_min: u16,
    /// Cell temperature in degrees Celsius.
    pub temp_c: f32,
    /// Terminal voltage in volts.
    pub volts: f32,
    /// Current in amperes (positive charging, negative discharging).
    pub amps: f32,
    /// Whether the battery reports an internal fault.
    pub has_fault: bool,
}

impl Default for BatteryStatus {
    fn default() -> Self {
        Self {
            charge_pct: 97.0,
            is_full: true,
            minutes_to_full: None,
            min_backup_min: 75,
            temp_c: 41.4,
            volts: 3.439,
            amps: 0.0,
            has_fault: false,
        }
    }
}

impl BatteryStatus {
    /// Computes the upper-left battery status sign given whether external power is present.
    #[must_use]
    pub fn sign(&self, has_external_power: bool) -> BatterySign {
        if self.has_fault {
            return BatterySign::Fault;
        }
        let tone = BatteryTone::of_minutes(self.min_backup_min);
        if !has_external_power {
            BatterySign::OnBattery(tone)
        } else if !self.is_full && self.amps > 0.01 {
            BatterySign::Charging(tone)
        } else {
            BatterySign::Hidden
        }
    }
}

/// Power state of the standby instrument.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PowerState {
    /// Powered and running normally.
    #[default]
    On,
    /// External power lost on the ground; counts down to automatic shutdown until `Stay On`.
    GroundCountdown(Duration),
    /// External power lost in flight (or `Stay On` chosen on the ground); running on battery.
    OnBattery {
        /// Whether the crew chose `Stay On` or lost power in flight.
        stay_on: bool,
    },
    /// Turned off from `System > Power Off` or countdown expiry.
    Off,
}

/// Handles power-loss transitions, ground shutdown countdown, and manual power-off / restart.
impl PowerState {
    /// Steps power state forward by `dt`.
    pub fn step(
        &mut self,
        dt: Duration,
        has_external_power: bool,
        is_on_ground: bool,
        stay_on_chosen: bool,
    ) {
        if *self == Self::Off {
            return;
        }
        if has_external_power {
            *self = Self::On;
            return;
        }
        match *self {
            Self::On if is_on_ground && !stay_on_chosen => {
                *self = Self::GroundCountdown(GROUND_SHUTDOWN);
            }
            Self::On => *self = Self::OnBattery { stay_on: true },
            Self::GroundCountdown(_) if stay_on_chosen || !is_on_ground => {
                *self = Self::OnBattery { stay_on: true };
            }
            Self::GroundCountdown(left) => {
                let next = left.saturating_sub(dt);
                *self = if next.is_zero() {
                    Self::Off
                } else {
                    Self::GroundCountdown(next)
                };
            }
            Self::OnBattery { .. } | Self::Off => {}
        }
    }

    /// Whether a knob touch/hold of `held` powers the unit back on from `Off`.
    #[must_use]
    pub fn can_power_on(self, has_external_power: bool, held: Duration) -> bool {
        if self != Self::Off {
            return false;
        }
        if has_external_power {
            true
        } else {
            held >= BATTERY_ON_MIN && held <= BATTERY_ON_MAX
        }
    }

    /// Banner text for external power loss: 02177-03a#s2-5-backup-battery.
    #[must_use]
    pub fn power_lost_banner(self) -> Option<PowerLostNotice> {
        match self {
            Self::GroundCountdown(left) => Some(PowerLostNotice::GroundCountdown {
                seconds_left: left.as_secs() as u32,
            }),
            Self::OnBattery { stay_on: true } => Some(PowerLostNotice::InFlight),
            Self::On | Self::OnBattery { stay_on: false } | Self::Off => None,
        }
    }
}

/// Power-loss notice displayed on the standby instrument.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerLostNotice {
    /// On the ground: countdown with `Stay On` and `Pwr Off` choices (`SYS-399`).
    GroundCountdown {
        /// Remaining whole seconds before shutdown.
        seconds_left: u32,
    },
    /// In flight: continues running on backup battery (`SYS-400`).
    InFlight,
}
