// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew is to hear: the chimes that call it to its alerts, the tones of the selected altitude and of the
//! autopilot, and the voice. Without the first avionics unit there are none: 02177-03b#audio-alerting-system-test.

use crate::crew_alerts::{CrewAlerts, Level};
use crate::voices::Saying;

/// What the crew is to hear after a step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Sounds {
    /// The chime of the crew alerts.
    pub chime: Option<Chime>,
    /// The tone of the altitude alerter sounds once.
    pub altitude_tone: bool,
    /// The tone of the autopilot: it goes on once that is disconnected, and sounds once as the test of its servos ends.
    pub autopilot_tone: Option<Chime>,
    /// The voice says this once.
    pub says: Option<Saying>,
}

impl Sounds {
    /// Whether something of it sounds once, and so anew each time that it is told.
    #[must_use]
    pub fn is_once(&self) -> bool {
        let is_once = |chime| chime == Some(Chime::Once);
        self.altitude_tone
            || self.says.is_some()
            || [self.chime, self.autopilot_tone].into_iter().any(is_once)
    }

    /// What there is to be heard after a further step that has `next`: all that sounds once, and a chime or a
    /// tone that goes on only if it still does.
    #[must_use]
    pub fn and_then(self, next: Self) -> Self {
        let and_then = |first: Option<Chime>, next: Option<Chime>| {
            let once = first.filter(|chime| *chime == Chime::Once);
            next.or(once)
        };
        Self {
            chime: and_then(self.chime, next.chime),
            altitude_tone: self.altitude_tone || next.altitude_tone,
            autopilot_tone: and_then(self.autopilot_tone, next.autopilot_tone),
            says: next.says.or(self.says),
        }
    }

    /// Only what goes on.
    #[must_use]
    pub fn that_goes_on(self) -> Self {
        let goes_on = |chime: &Chime| *chime == Chime::Repeats;
        Self {
            chime: self.chime.filter(goes_on),
            autopilot_tone: self.autopilot_tone.filter(goes_on),
            ..Self::default()
        }
    }
}

/// How a chime of the crew alerts or a tone sounds.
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
