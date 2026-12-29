// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window that puts a frequency of a page into a radio: 02177-03b#s4-2-auto-tuning-the-com-frequency.

use crate::radios::Which;
use crate::tuning::Kind;

/// A field of a radio into which a frequency can go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    /// Which of the two radios.
    pub radio: Which,
    /// Whether it is the active field.
    pub is_active: bool,
}

/// The lines of the window.
const PLACES: [Place; 4] = [
    Place {
        radio: Which::First,
        is_active: true,
    },
    Place {
        radio: Which::First,
        is_active: false,
    },
    Place {
        radio: Which::Second,
        is_active: true,
    },
    Place {
        radio: Which::Second,
        is_active: false,
    },
];

/// The window while it is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoadWindow {
    /// Into which kind of radio.
    pub kind: Kind,
    /// The frequency in kilohertz.
    pub khz: u32,
    /// Which line is highlighted, counted from the top and from zero.
    pub highlighted: usize,
}

impl LoadWindow {
    /// The window for this frequency. None when no radio of the aircraft can be tuned to it, as to that of a
    /// beacon. The standby field of the first radio is highlighted, as in 02177-03b#fig-4-5 and #fig-4-11, which is
    /// assumed for a window that has just opened.
    pub(crate) fn of(khz: u32) -> Option<Self> {
        Some(Self {
            kind: Kind::of(khz)?,
            khz,
            highlighted: 1,
        })
    }

    /// The lines of the window from the top.
    #[must_use]
    pub const fn places() -> [Place; 4] {
        PLACES
    }

    /// Goes so many lines down. It ends with the first and the last one, as a menu does.
    pub(crate) fn turn(&mut self, clicks: i8) {
        let last = PLACES.len().saturating_sub(1);
        let to = self.highlighted.saturating_add_signed(clicks.into());
        self.highlighted = to.min(last);
    }

    /// The field that is highlighted.
    pub(crate) fn chosen(&self) -> Option<Place> {
        PLACES.get(self.highlighted).copied()
    }
}

#[cfg(test)]
mod tests;
