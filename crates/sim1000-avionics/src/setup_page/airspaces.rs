// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The fields in the box for the alerts of the airspaces.

use super::entry::{BUFFER, Entry};
use crate::setup::{AirspaceAlerts, AirspaceKind};

/// A field of that box.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd)]
pub enum AirspaceField {
    /// By how much an airspace counts as higher and lower.
    Buffer,
    /// Whether there are messages for this kind.
    Alert(AirspaceKind),
}

impl AirspaceField {
    /// What the small ring does here. It switches at once: the guide has `ENT` for the number alone.
    pub(super) const fn turn(self, set: &mut AirspaceAlerts, clicks: i8) {
        if let Self::Alert(kind) = self {
            set.switch(kind, clicks > 0);
        }
    }

    /// Puts what is chosen here, and nothing else of it, into what counts.
    pub(super) const fn put(self, chosen: &AirspaceAlerts, to: &mut AirspaceAlerts) {
        match self {
            Self::Buffer => to.buffer_ft = chosen.buffer_ft,
            Self::Alert(kind) => to.switch(kind, chosen.is_on(kind)),
        }
    }

    /// The number that is entered here. None: something is switched.
    pub(super) fn entry(self, set: &AirspaceAlerts) -> Option<Entry> {
        let is_number = self == Self::Buffer;
        is_number.then(|| Entry::of(Some(i32::from(set.buffer_ft)), BUFFER))
    }
}
