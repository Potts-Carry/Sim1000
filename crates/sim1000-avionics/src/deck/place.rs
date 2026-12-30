// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Where the displays are built in, each of which can lose its power.

use crate::map::Layers;
use crate::unit::FlightUnit;

/// Where a display is built in.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Place<U> {
    /// None while it does not work.
    pub(super) unit: Option<U>,
    steps: u64,
}

impl<U> Default for Place<U> {
    fn default() -> Self {
        let (unit, steps) = (None, 0);
        Self { unit, steps }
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
    /// What lies on its map, if it shows one.
    pub layers: &'a Layers,
}

impl<U> Place<U> {
    /// The unit that takes the next step: the one that is there, or a `new` one. There is none in a display
    /// that does not work.
    pub(super) fn next(&mut self, works: bool, new: impl FnOnce() -> U) -> Option<&mut U> {
        if !works {
            self.unit = None;
            return None;
        }
        self.steps = self.steps.wrapping_add(1);
        Some(self.unit.get_or_insert_with(new))
    }

    pub(super) fn running<'a>(&'a self, layers: &'a Layers) -> Option<Running<'a, U>> {
        let steps = self.steps;
        let unit = self.unit.as_ref()?;
        Some(Running {
            unit,
            steps,
            layers,
        })
    }
}
