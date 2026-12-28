// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew is to hear: the chimes that call it to its alerts, the tone of the selected altitude, and the
//! voice.
//!
//! Not here yet: that there are none without the first avionics unit. Nothing tells whether that works.

use crate::crew_alerts::{CrewAlerts, Level};
use crate::voices::Saying;

/// What the crew is to hear after a step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Sounds {
    /// The chime of the crew alerts.
    pub chime: Option<Chime>,
    /// The tone of the altitude alerter sounds once.
    pub altitude_tone: bool,
    /// The voice says this once.
    pub says: Option<Saying>,
}

/// A chime of the crew alerts.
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
