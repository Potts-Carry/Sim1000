// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Whether the marker beacons are listened to. Their annunciation on the flight display does not depend on it.

use crate::flight_display::Marker;

/// How the crew listens to them: 02177-03b#s4-3-marker-beacon-receiver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub(super) enum MarkerSound {
    /// Not at all.
    #[default]
    Off,
    /// Each of them is heard.
    On,
    /// This one is not, and the next one will be.
    Muted(Marker),
}

impl MarkerSound {
    /// Hears which beacon is received. One that is muted is over when it is not received any more.
    pub(super) fn hear(&mut self, received: Option<Marker>) {
        if let Self::Muted(muted) = *self
            && received != Some(muted)
        {
            *self = Self::On;
        }
    }

    /// Presses the key while this beacon is received, or none.
    pub(super) const fn press(&mut self, received: Option<Marker>) {
        *self = match (*self, received) {
            (Self::Off, _) => Self::On,
            (Self::On, Some(marker)) => Self::Muted(marker),
            (Self::On, None) | (Self::Muted(_), _) => Self::Off,
        };
    }

    /// Whether the lamp of the key is lit. A beacon that is muted leaves it on.
    pub(super) const fn is_chosen(self) -> bool {
        !matches!(self, Self::Off)
    }

    /// Whether a beacon that is received is heard.
    pub(super) const fn is_heard(self) -> bool {
        matches!(self, Self::On)
    }
}
