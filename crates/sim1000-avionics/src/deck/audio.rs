// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The audio panel in the deck.

use super::Deck;
use crate::audio_panel::AudioPanel;

impl Deck {
    /// The audio panel after the last step. It has its own power, and works while both displays are dark.
    #[must_use]
    pub const fn audio_panel(&self) -> &AudioPanel {
        &self.audio
    }
}
