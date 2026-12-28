// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Whether the navigation by satellite can be relied on.
//!
//! Not here yet: a position that is there and yet not sure enough for the phase of the flight. No sensor
//! tells how sure it is.

use core::time::Duration;

use avionics_base::time::Time;

/// For so long it is said that the position is there again.
const RESTORED: Duration = Duration::from_secs(5);

/// What there is to say of the position from the satellites.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Integrity {
    /// Nothing: it can be relied on.
    #[default]
    Normal,
    /// There is none.
    Lost,
    /// It has just come back.
    Restored,
}

/// Watches whether there is a position. After the power comes on there is none at first, and the first one
/// counts as one that came back. Basis: assumed.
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
    pub(crate) fn step(&mut self, now: Time, has_position: bool) -> Integrity {
        if !has_position {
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
