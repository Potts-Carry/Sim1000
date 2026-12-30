// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! How light the two displays and their keys are.
//!
//! What the crew does not dim itself goes by the dimmer of the avionics on the panel. While no host tells of that it is
//! as light as it can be. A host that lights the keys of a bezel has here how much. Basis: assumed, requirement SYS-463.

use core::fmt;

use crate::softkeys::Display;

/// One percent in the unit of [`Intensity`].
const PERCENT: i32 = 100;
/// A dimmer that is not turned up as far as this share is turned off. Basis: assumed, requirement SYS-478.
const OFF: f32 = 0.1;

/// A share of the most light that a thing can give, in hundredths of a percent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Intensity(u16);

impl Intensity {
    /// All of it.
    pub const FULL: Self = Self(10_000);
    /// The least that the crew can set. A screen that it could not read is one that it could not set back either.
    pub const LEAST: Self = Self(500);

    /// That of what follows a dimmer, which is turned up to this share.
    ///
    /// By day it is turned off and the screens are not: a unit goes by the light that falls on it then, which is bright.
    fn by_dimmer(turned_up: Option<f32>) -> Self {
        let share = turned_up.filter(|share| *share >= OFF);
        share.map_or(Self::FULL, |share| {
            let of_all = libm::roundf(share.min(1.0) * f32::from(Self::FULL.0)) as u16;
            Self(of_all).clamp(Self::LEAST, Self::FULL)
        })
    }

    /// So many percent more, or less where that is negative.
    pub(crate) fn turned(self, percent: i32) -> Self {
        let to = i32::from(self.0).saturating_add(percent.saturating_mul(PERCENT));
        let to = to.clamp(i32::from(Self::LEAST.0), i32::from(Self::FULL.0));
        Self(u16::try_from(to).unwrap_or(self.0))
    }

    /// The share in linear light, from zero to one.
    #[must_use]
    pub fn light(self) -> f32 {
        f32::from(self.0) / f32::from(Self::FULL.0)
    }
}

impl Default for Intensity {
    fn default() -> Self {
        Self::FULL
    }
}

impl fmt::Display for Intensity {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "{}.{:02}%", self.0 / 100, self.0 % 100)
    }
}

/// By what a thing is dimmed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Backlight {
    /// By the control of its dimmer.
    #[default]
    Automatic,
    /// By the crew, which has set this.
    Manual(Intensity),
}

/// What of a display is lit from behind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Lit {
    /// Its screen.
    #[default]
    Screen,
    /// The keys of its bezel.
    Keys,
}

/// How one display is lit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct OfDisplay {
    screen: Backlight,
    keys: Backlight,
}

/// How both displays are lit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Backlights {
    flight: OfDisplay,
    multi_function: OfDisplay,
    /// How light all that is that goes by the dimmer.
    automatic: Intensity,
}

impl Backlights {
    /// How light this of the `display` is.
    #[must_use]
    pub const fn intensity(&self, display: Display, lit: Lit) -> Intensity {
        match self.of(display, lit) {
            Backlight::Automatic => self.automatic,
            Backlight::Manual(set) => set,
        }
    }

    /// Takes over how far the dimmer is turned up now. None: nobody tells of one.
    pub(crate) fn go_by(&mut self, turned_up: Option<f32>) {
        self.automatic = Intensity::by_dimmer(turned_up);
    }

    /// By what this of the `display` is dimmed.
    #[must_use]
    pub const fn of(&self, display: Display, lit: Lit) -> Backlight {
        let of = match display {
            Display::Flight => &self.flight,
            Display::MultiFunction => &self.multi_function,
        };
        match lit {
            Lit::Screen => of.screen,
            Lit::Keys => of.keys,
        }
    }

    /// Has this of the `display` dimmed so.
    pub(crate) const fn set(&mut self, display: Display, lit: Lit, to: Backlight) {
        let of = match display {
            Display::Flight => &mut self.flight,
            Display::MultiFunction => &mut self.multi_function,
        };
        match lit {
            Lit::Screen => of.screen = to,
            Lit::Keys => of.keys = to,
        }
    }
}

#[cfg(test)]
mod tests;
