// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the deck asks of the units that it does not hold: the radios and the transponder.

use avionics_base::transponder::Squawk;
use avionics_base::tuning::{Listen, Tune};

use super::Deck;

impl Deck {
    /// What the last step asks of the radios. Only a hand on a knob or a transfer key makes it ask. A
    /// host hands this on after each step, once: what is lost is not asked for again.
    pub fn asks(&self) -> impl Iterator<Item = Tune> + use<> {
        self.tuning
            .asks()
            .chain(self.counted.instruments.dme.ask())
            .chain(self.counted.instruments.adf.ask())
    }

    /// What the last step asks of how the radios are listened to. A host hands it on as it does with what
    /// [`asks`](Self::asks) gives. One that cannot leaves it, and the displays go back to what the radio says.
    pub fn listens(&self) -> impl Iterator<Item = Listen> + use<> {
        self.tuning.listens()
    }

    /// What the last step asks of the transponder. A host hands it on as it does with what
    /// [`asks`](Self::asks) gives, once.
    #[must_use]
    pub fn squawks(&self) -> Option<Squawk> {
        self.counted.transponder.squawks()
    }
}
