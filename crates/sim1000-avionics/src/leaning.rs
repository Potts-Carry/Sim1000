// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Leaning the mixture: which cylinder is selected, and the peaks that the assistance finds.

use core::num::NonZeroU8;

use crate::engine_strip::{CYLINDERS, EngineStrip, OfCylinders, StripPage, hottest};

/// By how many degrees Fahrenheit an exhaust must have cooled from its highest temperature before that
/// is its peak. Basis: assumed; the original does not say when a peak is found.
const COOLED: f32 = 10.0;

/// The highest temperature of one exhaust since the assistance was turned on.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Highest {
    fahrenheit: Option<f32>,
    is_peak: bool,
}

impl Highest {
    fn follow(&mut self, now: Option<f32>) {
        let Some(now) = now else {
            return;
        };
        let highest = self.fahrenheit.map_or(now, |before| before.max(now));
        self.fahrenheit = Some(highest);
        self.is_peak |= highest - now >= COOLED;
    }
}

/// What is remembered for the page for leaning. The default seeks the hottest cylinder, without the
/// assistance.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Leaning {
    /// The cylinder that was chosen by hand or at the start of the assistance.
    chosen: Option<NonZeroU8>,
    assistance: Option<OfCylinders<Highest>>,
}

impl Leaning {
    /// Whether the assistance is on.
    pub(crate) const fn is_assisting(&self) -> bool {
        self.assistance.is_some()
    }

    /// Selects the cylinder after the one that is `selected`, and after the last the first.
    pub(crate) fn select_next(&mut self, selected: Option<NonZeroU8>) {
        let next = self
            .chosen
            .or(selected)
            .and_then(|cylinder| cylinder.checked_add(1))
            .filter(|next| usize::from(next.get()) <= CYLINDERS);
        self.chosen = Some(next.unwrap_or(NonZeroU8::MIN));
    }

    /// Turns the assistance on or off. Either way the hottest cylinder is sought: at the start once,
    /// and after the end all the time.
    pub(crate) fn turn_assistance(&mut self) {
        self.chosen = None;
        self.assistance = match self.assistance {
            Some(_) => None,
            None => Some(OfCylinders::default()),
        };
    }

    /// What was the hottest in the flight before is no peak of this one.
    pub(crate) fn new_flight(&mut self) {
        if self.is_assisting() {
            *self = Self {
                chosen: None,
                assistance: Some(OfCylinders::default()),
            };
        }
    }

    /// The strip goes to this page, and every other one than that for leaning ends the assistance.
    pub(crate) fn turn_to(&mut self, page: StripPage) {
        if page != StripPage::Lean && self.is_assisting() {
            *self = Self::default();
        }
    }

    /// Follows the temperatures of the strip, and shows on it which cylinder is selected and the peaks.
    pub(crate) fn follow(&mut self, strip: &mut EngineStrip) {
        let hottest = hottest(&strip.cylinders).map(|hottest| hottest.cylinder);
        if let Some(all) = &mut self.assistance {
            // Without any temperature at the start, the first one that comes decides.
            self.chosen = self.chosen.or(hottest);
            for (highest, cylinder) in all.iter_mut().zip(&strip.cylinders) {
                highest.follow(cylinder.exhaust);
            }
        }
        strip.selected = self.chosen.or(hottest);
        strip.peaks = self
            .assistance
            .map(|all| all.map(|highest| highest.fahrenheit.filter(|_| highest.is_peak)));
    }
}

#[cfg(test)]
mod tests;
