// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The engine strip of both displays, and what the softkeys do with it.
//!
//! There is one: the display that is left goes on with the page and the cylinder that the crew has chosen, and with
//! the peaks that were found. Basis of that: assumed, requirement EIS-079.

use core::time::Duration;

use avionics_base::readings::Readings;
use avionics_base::time::Time;

use crate::engine_strip::{EngineStrip, StripPage};
use crate::gauges::GaugesError;
use crate::leaning::Leaning;
use crate::softkeys::levels::KeyState;
use crate::softkeys::{Key, Kind, TOP};
use crate::totalizer::{Entry, Totalizer};

/// The level of the softkeys for the engine, and those that lie in it.
const ENGINE_KEYS: &str = "Engine";
const LEAN_KEYS: &str = "Lean";
const SYSTEM_KEYS: &str = "System";
const FUEL_KEYS: &str = "GAL REM";
pub(crate) const LEVELS: [&str; 4] = [ENGINE_KEYS, LEAN_KEYS, SYSTEM_KEYS, FUEL_KEYS];

/// The keys for leaning.
const NEXT_CYLINDER: &str = "CYL SLCT";
const ASSISTANCE: &str = "Assist";

/// The strip and what is remembered for it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Strip {
    shown: EngineStrip,
    leaning: Leaning,
}

impl Strip {
    /// What it shows.
    pub(crate) const fn shown(&self) -> &EngineStrip {
        &self.shown
    }

    /// Goes on to what the units say at `now`, and how long the engine was `in_service` and what its totalizer
    /// has counted.
    pub(crate) fn read(
        &mut self,
        now: Time,
        readings: &Readings<'_>,
        counted: (Duration, &Totalizer),
    ) -> Result<(), GaugesError> {
        let gauges = self.shown.read(now, readings, counted);
        self.leaning.follow(&mut self.shown);
        gauges
    }

    /// Forgets what was measured in the flight before.
    pub(crate) fn new_flight(&mut self) {
        self.leaning.new_flight();
    }

    /// Does what `key` does, which was pressed while the level `before` was open.
    pub(crate) fn press(&mut self, key: &Key<'_>, before: &str, fuel: &mut Totalizer) {
        match key.label {
            NEXT_CYLINDER => self.leaning.select_next(self.shown.selected),
            ASSISTANCE => self.leaning.turn_assistance(),
            _ => {}
        }
        if let Some(entry) = Entry::of(key.label) {
            fuel.enter(entry);
        }
        // Time has closed the level with the key that ends the assistance, and its page is still there: the way
        // back to that key is not to end it.
        let is_way_back = self.leaning.is_assisting() && before == TOP;
        if let Kind::Level(to) = key.kind
            && let Some(page) = page_after(before, to).filter(|_| !is_way_back)
        {
            self.shown.page = page;
            self.leaning.turn_to(page);
        }
    }

    /// How a key stands that does something with the strip and opens no level. None for any other.
    pub(crate) fn state(&self, key: &Key<'_>) -> Option<KeyState> {
        let is_assisting = self.leaning.is_assisting();
        // Each display has levels of its own, and with those of the other one the page may have changed. No key does
        // anything to a page that nobody sees.
        let is_elsewhere = page_of(key.label).is_some_and(|page| page != self.shown.page);
        match key.label {
            _ if is_elsewhere => Some(KeyState::Unavailable),
            NEXT_CYLINDER if is_assisting || self.shown.is_alarming => Some(KeyState::Unavailable),
            ASSISTANCE if is_assisting => Some(KeyState::On),
            NEXT_CYLINDER | ASSISTANCE => Some(KeyState::Ready),
            label => Entry::of(label).map(|_| KeyState::Ready),
        }
    }
}

/// The page to which this key does something. None for a key that has nothing to do with the strip.
fn page_of(label: &str) -> Option<StripPage> {
    match label {
        NEXT_CYLINDER | ASSISTANCE => Some(StripPage::Lean),
        _ => Entry::of(label).map(|_| StripPage::System),
    }
}

/// The page of the strip after a key that opens the level `to`, and `before` which level was open. None
/// when the key has nothing to do with the strip.
fn page_after(before: &str, to: &str) -> Option<StripPage> {
    match (before, to) {
        (_, LEAN_KEYS) => Some(StripPage::Lean),
        (_, SYSTEM_KEYS | FUEL_KEYS) => Some(StripPage::System),
        // Back from the level of the engine, too.
        (_, ENGINE_KEYS) | (ENGINE_KEYS, TOP) => Some(StripPage::Engine),
        _ => None,
    }
}
