// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Where the displays are built in, each of which can lose its power.

use crate::unit::FlightUnit;

/// Where a display is built in.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Place<U> {
    /// None while it does not work.
    pub(super) unit: Option<U>,
    steps: u64,
    /// It has been seen without power, so the unit that is there has begun with its power.
    was_dark: bool,
}

impl<U> Default for Place<U> {
    fn default() -> Self {
        Self {
            unit: None,
            steps: 0,
            was_dark: false,
        }
    }
}

/// A display that works.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Running<'a, U = FlightUnit> {
    /// What it knows and shows.
    pub unit: &'a U,
    /// How many steps the units in its place have taken. It goes on when one gets its power back. When
    /// it stands still and the deck is not [paused](super::Deck::is_paused), nothing works there and the picture
    /// is not to be believed.
    pub steps: u64,
}

impl<U> Place<U> {
    /// The unit that takes the next step: the one that is there, or a `new` one, which hears whether the display was
    /// dark before. There is none in a display that does not work.
    pub(super) fn next(&mut self, works: bool, new: impl FnOnce(bool) -> U) -> Option<&mut U> {
        if !works {
            (self.unit, self.was_dark) = (None, true);
            return None;
        }
        self.steps = self.steps.wrapping_add(1);
        let was_dark = self.was_dark;
        Some(self.unit.get_or_insert_with(|| new(was_dark)))
    }

    pub(super) fn running(&self) -> Option<Running<'_, U>> {
        let steps = self.steps;
        let unit = self.unit.as_ref()?;
        Some(Running { unit, steps })
    }
}
