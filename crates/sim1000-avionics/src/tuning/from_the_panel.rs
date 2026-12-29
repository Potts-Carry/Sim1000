// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The volumes of the radios as the knob of the audio panel sets them. They are the same that the knobs of the
//! displays turn.

use avionics_base::time::Time;

use super::{Kind, Pair, Tuning};
use crate::audio_panel::{RadioVolume, RadioVolumes};

impl Tuning {
    /// Turns the volume of a radio at `now`.
    pub(crate) fn turn_volume(&mut self, turned: RadioVolume, now: Time) {
        let RadioVolume { kind, which, by } = turned;
        let pair = match kind {
            Kind::Com => &mut self.com,
            Kind::Nav => &mut self.nav,
        };
        pair.radio(which).listening.turn(by, now);
    }

    /// What volume each radio has or will have.
    pub(crate) fn volumes(&self) -> RadioVolumes {
        let of = |pair: &Pair| [&pair.first, &pair.second].map(|radio| radio.listening.volume());
        [of(&self.com), of(&self.nav)]
    }
}
