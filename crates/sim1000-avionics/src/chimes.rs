// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew is to hear: the chimes that call it to its alerts, the tone of the selected altitude, and the
//! voice. Without the first avionics unit there are none: 02177-03b#audio-alerting-system-test.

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

impl Sounds {
    /// Whether something of it sounds once, and so anew each time that it is told.
    #[must_use]
    pub fn is_once(&self) -> bool {
        self.altitude_tone || self.says.is_some() || self.chime == Some(Chime::Once)
    }

    /// What there is to be heard after a further step that has `next`: all that sounds once, and a chime that
    /// goes on only if it still does.
    #[must_use]
    pub fn and_then(self, next: Self) -> Self {
        let once = self.chime.filter(|chime| *chime == Chime::Once);
        Self {
            chime: next.chime.or(once),
            altitude_tone: self.altitude_tone || next.altitude_tone,
            says: next.says.or(self.says),
        }
    }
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
