// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The scale of the bar along the plan: that of the phase of the flight, or a narrower one that the crew has
//! chosen.

use avionics_base::legs::Moving;

use super::FlightPlan;
use super::phases::{CourseScale, Phase};
use crate::setup::ScaleChoice;

impl Phase {
    /// The scale that the crew has chosen, where it takes the place of that of this phase: it is narrower, and
    /// the flight is enroute or terminal. That it does so over the ocean too is assumed.
    fn narrowed(self, chosen: ScaleChoice) -> Option<f64> {
        match self {
            Self::Enroute | Self::Oceanic | Self::Terminal => {
                chosen.full_nm().filter(|nm| *nm < self.full_nm())
            }
            Self::Departure | Self::Approach(_) | Self::MissedApproach => None,
        }
    }
}

impl FlightPlan {
    /// Takes over what the crew has chosen. Another choice counts at once, and is no way to be flown: assumed. An
    /// approach has a scale of its own, which may still be on its way to that.
    pub(super) fn choose_scale(&mut self, chosen: ScaleChoice) {
        if self.chosen != chosen {
            self.chosen = chosen;
            let is_approach = matches!(self.phase, Some(Phase::Approach(_)));
            self.scale = self.scale.filter(|_| is_approach);
        }
    }

    /// The scale that the crew has chosen, where that of the phase would be wider.
    pub(super) fn narrowed(&self) -> Option<f64> {
        self.phase?.narrowed(self.chosen)
    }

    /// Brings the scale to where the aircraft is.
    pub(super) fn scale_at(&mut self, moving: &Moving) {
        let phase = self.phase.unwrap_or(Phase::Terminal);
        let on_final = self.final_course();
        let full_nm = match (phase, on_final) {
            (Phase::Approach(_), Some((_, course))) => course.full_nm(moving.at),
            _ => self.narrowed().unwrap_or(phase.full_nm()),
        };
        let scale = CourseScale::next(self.scale, moving.at, phase, full_nm);
        self.scale = self.navigation.active().map(|_| scale);
    }

    /// The deviation at the second dot now, nautical miles. While no leg is flown it is what it would be, and
    /// None as long as nobody knows where on its leg the flight is.
    pub(crate) fn full_nm(&self) -> Option<f64> {
        let by_phase = || Some(self.narrowed().unwrap_or(self.phase?.full_nm()));
        self.scale.map(|scale| scale.full_nm).or_else(by_phase)
    }
}
