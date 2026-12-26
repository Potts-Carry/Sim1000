// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The fuel that is reckoned: what was used, from the fuel flow, and what must be left of the load that the
//! crew has entered. The gauges of the tanks have no part in it.

use core::time::Duration;

/// The most that can be entered, in gallons: the usable fuel of full tanks. Basis: assumed; the original
/// has a softkey that enters it and does not say what more would do.
const FULL: f64 = 53.0;

/// What a softkey does to it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Entry {
    /// Nothing remains and nothing was used.
    Reset,
    /// So many gallons more remain, or fewer.
    Add(f64),
    /// So many gallons remain.
    Set(f64),
}

impl Entry {
    /// That of the softkey with this label, if it has to do with the fuel.
    pub(crate) fn of(label: &str) -> Option<Self> {
        Some(match label {
            "RST Fuel" => Self::Reset,
            "-10 GAL" => Self::Add(-10.0),
            "-1 GAL" => Self::Add(-1.0),
            "+1 GAL" => Self::Add(1.0),
            "+10 GAL" => Self::Add(10.0),
            "35 GAL" => Self::Set(35.0),
            "53 GAL" => Self::Set(FULL),
            _ => return None,
        })
    }
}

/// Gallons that were used and that remain. The default is one that was reset.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Totalizer {
    used: f64,
    remaining: f64,
}

impl Totalizer {
    /// Gallons that were used since the last reset.
    #[must_use]
    pub const fn used(&self) -> f64 {
        self.used
    }

    /// Gallons that remain of what was entered, never less than none.
    #[must_use]
    pub const fn remaining(&self) -> f64 {
        self.remaining
    }

    /// Counts what went to the engine in the time that `passed`, at so many gallons an hour.
    pub(crate) fn flow(&mut self, gallons_an_hour: f64, passed: Duration) {
        let went = gallons_an_hour * passed.as_secs_f64() / 3_600.0;
        if went.is_finite() && went > 0.0 {
            self.used += went;
            self.remaining = (self.remaining - went).max(0.0);
        }
    }

    /// Does what the crew enters. What was used changes only with a reset.
    pub(crate) fn enter(&mut self, entry: Entry) {
        self.remaining = match entry {
            Entry::Reset => {
                self.used = 0.0;
                0.0
            }
            Entry::Add(gallons) => (self.remaining + gallons).clamp(0.0, FULL),
            Entry::Set(gallons) => gallons,
        };
    }
}

#[cfg(test)]
mod tests;
