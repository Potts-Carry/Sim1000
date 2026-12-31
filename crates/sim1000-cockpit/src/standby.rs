// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Opt-in standalone circular standby instrument helper pairing [`StandbyUnit`] with [`StandbyFace`].

use sim_glass_screen::Offer;
use sim1000::{FaceError, StandbyFace};
use sim1000_avionics::flight_display::standby::battery::PowerState;
use sim1000_avionics::flight_display::standby::controls::StandbyAct;
use sim1000_avionics::flight_display::standby::{StandbyInput, StandbyShown, StandbyUnit};
use tracing::error;

/// Whether a standby snapshot contains valid attitude, airspeed, and altitude to fly by.
fn is_flown_by(shown: &StandbyShown) -> bool {
    shown.power != PowerState::Off
        && shown.attitude.pitch.valid().is_some()
        && shown.attitude.bank.valid().is_some()
        && shown.ias_kt.is_some_and(f64::is_finite)
        && shown.altitude_ft.is_some_and(f64::is_finite)
}

/// Optional host wrapper that steps a [`StandbyUnit`] and renders it through [`StandbyFace`].
#[derive(Debug, Clone)]
pub struct StandbyDisplay {
    unit: StandbyUnit,
    face: StandbyFace,
    steps: u64,
    told: bool,
}

impl StandbyDisplay {
    /// Creates a powered-off standby display ready to step and render.
    pub fn new() -> Result<Self, FaceError> {
        Ok(Self {
            unit: StandbyUnit::new(),
            face: StandbyFace::new()?,
            steps: 0,
            told: false,
        })
    }

    /// Borrows the underlying standby unit state.
    #[must_use]
    pub const fn unit(&self) -> &StandbyUnit {
        &self.unit
    }

    /// Borrows the underlying standby unit mutably.
    pub const fn unit_mut(&mut self) -> &mut StandbyUnit {
        &mut self.unit
    }

    /// Applies one bezel control action to the standby unit.
    pub fn act(&mut self, act: StandbyAct) {
        self.unit.act(act);
    }

    /// Advances the standby unit by one step.
    pub fn step(&mut self, input: StandbyInput) {
        self.unit.step(input);
        self.steps = self.steps.wrapping_add(1);
    }

    /// Renders the current standby snapshot into an [`Offer`], logging once on failure.
    pub fn offer(&mut self) -> Option<Offer> {
        self.offer_of(&self.unit.shown(), self.steps)
    }

    /// Renders an external [`StandbyShown`] snapshot with the given step count into an [`Offer`].
    pub fn offer_of(&mut self, shown: &StandbyShown, steps: u64) -> Option<Offer> {
        let frame = match self.face.frame(shown) {
            Ok(frame) => frame,
            Err(error) => {
                if !std::mem::replace(&mut self.told, true) {
                    error!(%error, "the standby display has no frame");
                }
                return None;
            }
        };
        self.told = false;
        Some(Offer {
            frame,
            steps,
            is_flown_by: is_flown_by(shown),
        })
    }
}
