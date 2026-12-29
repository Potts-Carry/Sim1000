// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The minimum altitude of an approach, which the crew sets, and how the aircraft stands to it.

use crate::temperature_compensation::DestinationAir;

mod approach;

pub(crate) use approach::{Approach, MinimumOf};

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
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MinimumAltitude {
    /// What the crew has set, in feet.
    pub feet: u16,
    /// What the temperature makes of it, if the crew wants that.
    pub compensated: Option<Compensated>,
    /// How the aircraft stands to it.
    pub stage: Stage,
}

impl MinimumAltitude {
    /// At which altitude it is told, in feet. None while something is missing for the compensated one: the
    /// one that was set would be too low in cold air. Basis of that: assumed.
    #[must_use]
    pub const fn told_at(&self) -> Option<u16> {
        match self.compensated {
            Some(compensated) => compensated.feet,
            None => Some(self.feet),
        }
    }
}

/// A minimum altitude that is corrected for the temperature.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Compensated {
    /// The air by which it is corrected. None without an airport where the flight ends.
    pub air: Option<DestinationAir>,
    /// The corrected altitude in feet, once all that it needs is known.
    pub feet: Option<u16>,
}

/// What the crew has chosen, in the order of the window from the left.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Kind {
    /// There is none.
    #[default]
    Off,
    /// As it was set.
    Barometric,
    /// Corrected for the temperature.
    Compensated,
}

const KINDS: [Kind; 3] = [Kind::Off, Kind::Barometric, Kind::Compensated];

/// The setting of the crew. At first it is off, at zero feet.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Minimum {
    kind: Kind,
    feet: u16,
    /// What becomes of it in the air at the destination.
    compensated: Compensated,
    /// The highest altitude in feet that the aircraft has had since it left the ground.
    highest: Option<f64>,
    stage: Stage,
    voice: Voice,
}

/// How far the voice is, which speaks once for each time that the aircraft comes down to the altitude.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum Voice {
    /// The altitude has just been set. While the crew turns it past the altitude of the aircraft there is nothing to
    /// say: the aircraft has not come down to it. Basis: assumed.
    #[default]
    New,
    /// The aircraft is or was above it.
    Ready,
    /// It speaks in this step, at so many feet.
    Speaks(u16),
    /// It has spoken. A gust that carries the aircraft up and down again does not call it a second time: it is
    /// ready when the aircraft has been as high as for the first time, also while there was no minimum to be told,
    /// or when another altitude has come of it that lies below the aircraft. Basis: assumed.
    HasSpoken {
        /// At so many feet.
        at: u16,
        /// The highest altitude since then.
        highest: f64,
    },
}

impl Voice {
    /// What was said was said in one step.
    fn said(self) -> Self {
        match self {
            Self::Speaks(at) => Self::HasSpoken {
                at,
                highest: f64::from(at),
            },
            Self::New | Self::Ready | Self::HasSpoken { .. } => self,
        }
    }

    /// Whether it is ready with the aircraft at this `altitude`, for a minimum that is `told_at` so many feet. While
    /// the temperature is missing the altitude as it was `set` tells whether the aircraft is above a new one.
    fn at(self, altitude: f64, told_at: Option<u16>, set: u16) -> Self {
        match self {
            Self::New if altitude > f64::from(told_at.unwrap_or(set)) => Self::Ready,
            Self::HasSpoken { at, highest } => {
                let highest = highest.max(altitude);
                let is_ready = told_at.is_some_and(|told| {
                    let feet = f64::from(told);
                    altitude > feet && (told != at || highest - feet >= ARMED)
                });
                if is_ready {
                    Self::Ready
                } else {
                    Self::HasSpoken { at, highest }
                }
            }
            Self::New | Self::Ready | Self::Speaks(_) => self,
        }
    }
}

impl Minimum {
    /// Whether there is one.
    pub(crate) const fn is_on(&self) -> bool {
        !matches!(self.kind, Kind::Off)
    }

    /// Whether it goes by the temperature.
    pub(crate) const fn is_compensated(&self) -> bool {
        matches!(self.kind, Kind::Compensated)
    }

    /// Chooses another kind, so many places to the right. The figures stay. Basis of that: assumed.
    pub(crate) fn choose(&mut self, clicks: i8) {
        let place = KINDS.iter().position(|kind| *kind == self.kind);
        let to = place
            .unwrap_or_default()
            .saturating_add_signed(clicks.into());
        self.become_of(KINDS.get(to).copied().unwrap_or(Kind::Compensated));
    }

    /// Sets it so many clicks higher.
    pub(crate) fn turn(&mut self, clicks: i8) {
        let more = i32::from(clicks).saturating_mul(STEP);
        let to = i32::from(self.feet).saturating_add(more);
        self.lie_at(u16::try_from(to.max(0)).unwrap_or(HIGHEST).min(HIGHEST));
    }

    /// Takes over what the crew has `set` elsewhere, as if it had been set here.
    pub(crate) fn take(&mut self, set: &Self) {
        self.become_of(set.kind);
        self.lie_at(set.feet);
    }

    fn become_of(&mut self, kind: Kind) {
        if self.kind != kind {
            let voice = match self.voice.said() {
                // Below one that is only now switched on the aircraft did not come down to it.
                Voice::Ready if !self.is_on() => Voice::New,
                voice => voice,
            };
            *self = Self {
                kind,
                feet: self.feet,
                highest: self.highest,
                voice,
                ..Self::default()
            };
        }
    }

    fn lie_at(&mut self, feet: u16) {
        if self.feet != feet {
            *self = Self {
                kind: self.kind,
                feet,
                highest: self.highest,
                ..Self::default()
            };
        }
    }

    /// Goes on to this altitude in feet. While it is not known there is nothing to tell, and the aircraft
    /// need not climb again afterwards. Nor need it when the setting or the `air` at the destination is another:
    /// what counts is whether the aircraft has been high enough above it since the ground, so that a figure
    /// entered late on the way down to the runway is told too. Basis of all: assumed. With the air comes how high
    /// above the sea the altimeter shows zero.
    pub(crate) fn step(
        &mut self,
        altitude: Option<f64>,
        on_ground: bool,
        air: Option<(DestinationAir, i16)>,
    ) {
        self.stage = Stage::Set;
        self.voice = self.voice.said();
        let feet = air.and_then(|(air, zero_ft)| air.compensated_above(self.feet, zero_ft));
        let air = air.map(|(air, _)| air);
        self.compensated = Compensated { air, feet };
        if on_ground {
            self.highest = None;
        }
        let Some(altitude) = altitude.filter(|_| !on_ground) else {
            return;
        };
        let highest = self.highest.map_or(altitude, |before| before.max(altitude));
        self.highest = Some(highest);
        let told_at = self.shown().and_then(|shown| shown.told_at());
        self.voice = self.voice.at(altitude, told_at, self.feet);
        let Some(told_at) = told_at else {
            return;
        };
        let feet = f64::from(told_at);
        if highest - feet >= ARMED {
            self.stage = match altitude - feet {
                above if above <= 0.0 => Stage::Reached,
                above if above <= NEAR => Stage::Near,
                _ => Stage::Set,
            };
        }
        if self.stage == Stage::Reached && self.voice == Voice::Ready {
            self.voice = Voice::Speaks(told_at);
        }
    }

    /// Whether the voice speaks in the last step.
    pub(crate) fn speaks(&self) -> bool {
        matches!(self.voice, Voice::Speaks(_))
    }

    /// Disarms the setting when a new flight begins; the configured altitude and switch stay.
    pub(crate) const fn new_flight(&mut self) {
        self.highest = None;
        self.stage = Stage::Set;
        self.voice = Voice::New;
    }

    /// What is shown of it, if there is one.
    pub(crate) fn shown(&self) -> Option<MinimumAltitude> {
        self.is_on().then_some(MinimumAltitude {
            feet: self.feet,
            compensated: self.is_compensated().then_some(self.compensated),
            stage: self.stage,
        })
    }
}

#[cfg(test)]
mod tests;
