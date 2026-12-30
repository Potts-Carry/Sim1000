// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Who hears what over the audio panel of this aircraft: 02177-03b#s4-5-intercom.

use sim1000_avionics::audio_panel::hearing::Wiring;

/// No key of the intercom cuts a pilot off from the radios and the alerts, and the passengers hear the alerts together
/// with the radios. It stands here because other panels have other rules.
pub const HEARING: Wiring = Wiring {
    copilot_is_never_cut_off: true,
    passengers_hear_alerts: true,
};

#[cfg(test)]
mod tests;
