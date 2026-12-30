// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The deck with an autopilot, beside a simulator that lets it move the servos.

use avionics_afcs::demand::ServoDemand;

use super::{Beside, Observation};
use crate::autopilot::install_autopilot;

impl<O: Observation> Beside<O> {
    /// The same with the autopilot of the aircraft, for a simulator whose servos do what it wants. Without one the keys
    /// for it do nothing.
    #[must_use]
    pub fn with_autopilot(mut self) -> Self {
        install_autopilot(&mut self.deck);
        self
    }

    /// What the servos of the autopilot are to do until the next turn: nothing, where it has none or after a step that
    /// was not taken.
    #[must_use]
    pub const fn servo_demand(&self) -> ServoDemand {
        self.servo_demand
    }
}
