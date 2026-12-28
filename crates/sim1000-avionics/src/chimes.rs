// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The chimes that call the crew to its alerts.
//!
//! Not here yet: that there are none without the first avionics unit. Nothing tells whether that works.

use crate::crew_alerts::{CrewAlerts, Level};

/// What the crew is to hear.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Chime {
    /// It sounds again and again for as long as this is told.
    Repeats,
    /// It sounds once.
    Once,
}

impl Chime {
    /// That of these alerts. While a warning rings a new caution is not heard on its own.
    pub(crate) fn of(alerts: &CrewAlerts) -> Option<Self> {
        if alerts.waits(Level::Warning) {
            return Some(Self::Repeats);
        }
        let is_new = alerts.came() == Some(Level::Caution);
        is_new.then_some(Self::Once)
    }
}
