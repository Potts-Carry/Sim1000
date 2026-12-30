// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Whether the navigation by satellite can be relied on.
//!
//! Not here yet: that one phase of the flight wants a surer position than another. A receiver tells only
//! whether it vouches for its own.

use core::time::Duration;

use avionics_base::readings::{Position, Readings, UnitKind};
use avionics_base::time::Time;

use crate::unit::told;

pub mod augmentation;

/// For so long it is said that the position is there again.
const RESTORED: Duration = Duration::from_secs(5);

/// What there is to say of the position from the satellites.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Integrity {
    /// Nothing: it can be relied on.
    #[default]
    Normal,
    /// There is none, or its receiver does not vouch for it.
    Lost,
    /// It has just come back.
    Restored,
}

/// Whether the navigation can go by this position: there is one, and its receiver does not say that it does not
/// vouch for it. One that says nothing of that is believed. Basis of the last: assumed, requirement PFD-291.
pub(crate) fn is_sure(position: &Position) -> bool {
    position.place().is_some() && position.is_vouched_for.known() != Some(false)
}

/// Watches whether there is a position that is sure. After the power comes on there is none at first, and the
/// first one counts as one that came back. Basis: assumed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Watch {
    #[default]
    Without,
    /// It has just come back.
    Back {
        since: Time,
    },
    With,
}

impl Watch {
    /// Goes on to `now`, and tells what there is to say.
    pub(crate) fn step(&mut self, now: Time, readings: &Readings<'_>) -> Integrity {
        let position = told(readings.position, UnitKind::SatelliteReceiver, 1, now);
        if !is_sure(&position) {
            *self = Self::Without;
            return Integrity::Lost;
        }
        let since = match *self {
            Self::Without => now,
            // A clock that is set back begins anew.
            Self::Back { since } => since.min(now),
            Self::With => return Integrity::Normal,
        };
        if now.since(since).is_some_and(|gone| gone < RESTORED) {
            *self = Self::Back { since };
            Integrity::Restored
        } else {
            *self = Self::With;
            Integrity::Normal
        }
    }
}
