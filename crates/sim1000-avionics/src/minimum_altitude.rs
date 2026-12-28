// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The minimum altitude of an approach, which the crew sets, and how the aircraft stands to it.
//!
//! Not here yet: the altitude that is corrected for the temperature, the voice, and the activation of
//! another approach, which sets it back.

/// The highest that can be set, in feet. The lowest is zero.
const HIGHEST: u16 = 16_000;
/// What a click of the knob adds, in feet. Basis: assumed.
const STEP: i32 = 10;
/// The aircraft is near when no more than so many feet are left.
const NEAR: f64 = 100.0;
/// So many feet above the setting the aircraft must have been before anything is told.
const ARMED: f64 = 150.0;

/// How the aircraft stands to the minimum altitude.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Stage {
    /// It is far above, or there is nothing to tell.
    #[default]
    Set,
    /// It is near.
    Near,
    /// It is there, or lower.
    Reached,
}

/// A minimum altitude as it is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MinimumAltitude {
    /// In feet.
    pub feet: u16,
    /// How the aircraft stands to it.
    pub stage: Stage,
}

/// The setting of the crew. At first it is off, at zero feet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Minimum {
    is_on: bool,
    feet: u16,
    /// The aircraft has been high enough above it.
    is_armed: bool,
    stage: Stage,
}

impl Minimum {
    /// Whether there is one.
    pub(crate) const fn is_on(&self) -> bool {
        self.is_on
    }

    /// Switches it on or off. The figures stay. Basis of that: assumed.
    pub(crate) fn switch(&mut self, is_on: bool) {
        if self.is_on != is_on {
            *self = Self {
                is_on,
                feet: self.feet,
                ..Self::default()
            };
        }
    }

    /// Sets it so many clicks higher, and begins anew to watch.
    pub(crate) fn turn(&mut self, clicks: i8) {
        let more = i32::from(clicks).saturating_mul(STEP);
        let to = i32::from(self.feet).saturating_add(more);
        let feet = u16::try_from(to.max(0)).unwrap_or(HIGHEST).min(HIGHEST);
        if self.feet != feet {
            *self = Self {
                is_on: self.is_on,
                feet,
                ..Self::default()
            };
        }
    }

    /// Goes on to this altitude in feet. While it is not known there is nothing to tell, and the aircraft
    /// need not climb again afterwards. Basis of both: assumed.
    pub(crate) fn step(&mut self, altitude: Option<f64>, on_ground: bool) {
        self.stage = Stage::Set;
        if on_ground {
            self.is_armed = false;
        }
        let Some(altitude) = altitude.filter(|_| self.is_on && !on_ground) else {
            return;
        };
        let above = altitude - f64::from(self.feet);
        self.is_armed |= above >= ARMED;
        if self.is_armed {
            self.stage = match above {
                _ if above <= 0.0 => Stage::Reached,
                _ if above <= NEAR => Stage::Near,
                _ => Stage::Set,
            };
        }
    }

    /// Disarms the setting when a new flight begins; the configured altitude and switch stay.
    pub(crate) const fn new_flight(&mut self) {
        self.is_armed = false;
        self.stage = Stage::Set;
    }

    /// What is shown of it, if there is one.
    pub(crate) fn shown(&self) -> Option<MinimumAltitude> {
        let (feet, stage) = (self.feet, self.stage);
        self.is_on.then_some(MinimumAltitude { feet, stage })
    }
}

#[cfg(test)]
mod tests;
