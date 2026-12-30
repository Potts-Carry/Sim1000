// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the audio panel does to the radios: on which the crew talks, and their volumes as its knob sets them. These
//! are the same that the knobs of the displays turn.

use avionics_base::time::Time;

use super::{Kind, Pair, Tuning};
use crate::audio_panel::{AudioPanel, RadioVolume, RadioVolumes};
use crate::radios::Which;

impl Tuning {
    /// Hears from the `panel` on which radios the crew talks, and whether somebody does now.
    pub(crate) fn talk_on(&mut self, panel: &AudioPanel) {
        self.talks_on = panel.talks_on();
        self.com.first.is_talked_on = panel.transmits(Which::First);
        self.com.second.is_talked_on = panel.transmits(Which::Second);
    }

    /// The frequency on which the crew talks. When each pilot has a radio it is that of the pilot on the left.
    /// Basis: assumed, requirement CNS-218. None while the crew talks on none.
    pub(crate) fn talks_on(&self) -> Option<u32> {
        let radio = match self.talks_on {
            [true, _] => &self.com.first,
            [false, true] => &self.com.second,
            [false, false] => return None,
        };
        radio.frequencies()?.active
    }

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
