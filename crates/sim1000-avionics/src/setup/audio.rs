// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew sets of the things that it hears. The deck sounds nothing itself: a host asks for these.

use serde::{Deserialize, Serialize};

/// Whose voice says the alerts: 02177-03b#s1-4-audio-alerts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Voice {
    /// That of a woman, as 02177-03b#fig-1-14 has it.
    #[default]
    Female,
    /// That of a man.
    Male,
}

/// How a headset gives the radios to its two ears.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Headset {
    /// Each radio to talk with is heard from a side of its own.
    pub is_spatial: bool,
    /// The left and the right side are exchanged.
    pub is_swapped: bool,
}

/// Everything in the box `Audio`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Audio {
    /// The voice of the alerts.
    pub voice: Voice,
    /// The headset of the pilot.
    pub pilot: Headset,
    /// The headset of the copilot.
    pub copilot: Headset,
}
