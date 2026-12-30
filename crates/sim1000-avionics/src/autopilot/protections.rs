// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What keeps the aircraft away from its limits: how that stands for the crew alerts and for the page on which the crew
//! switches it.

use avionics_afcs::installation::CheckedInstallation;
use avionics_afcs::shown::{ServoTest, Shown, SpeedLimit};
use avionics_base::readings::Axis;

/// The default is an aircraft without an autopilot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Protections {
    /// The crew has left the force against unusual attitudes and airspeeds on. None: the aircraft has none.
    pub(crate) stability: Option<bool>,
    /// The servos cannot make that force.
    pub(crate) has_failed: bool,
    /// The nose goes down and the modes wait, because the aircraft is too slow.
    pub(crate) keeps_speed: bool,
    /// To what the crew has switched the force since the last step.
    asked: Option<bool>,
}

impl Protections {
    /// How they stand in this aircraft after a step.
    pub(super) fn of(shown: &Shown, installed: &CheckedInstallation) -> Self {
        let has_stability = installed.get().stability.is_some();
        let servos = &shown.servos;
        let has_lost = servos.has_system_failed
            || servos.has_failed(Axis::Roll)
            || servos.has_failed(Axis::Pitch)
            || servos.test == ServoTest::Failed;
        let is_slow = shown.speed.beyond == Some(SpeedLimit::Slowest);
        Self {
            stability: has_stability.then_some(shown.protection.is_on),
            has_failed: has_stability && has_lost,
            keeps_speed: shown.speed.acts && is_slow,
            asked: None,
        }
    }

    /// The crew switches the force on or off, where there is one.
    pub(crate) fn switch(&mut self, is_on: bool) {
        self.asked = self.stability.map(|_| is_on);
    }

    /// Takes out to what the crew has switched it since the last step.
    pub(super) const fn take_asked(&mut self) -> Option<bool> {
        self.asked.take()
    }
}

#[cfg(test)]
mod tests {
    use avionics_afcs::shown::{FailedServos, ServosShown};

    use super::*;
    use crate::autopilot::installation::{OF_172S, read};

    /// Either a roll or a pitch servo failure alone marks protection failed.
    ///
    /// [2: ANN-042]
    #[test]
    fn roll_or_pitch_servo_failure_alone_marks_protection_failed() {
        let installed = read(OF_172S).unwrap().installation.checked().unwrap();
        let healthy = Shown {
            servos: ServosShown {
                test: ServoTest::Passed,
                ..ServosShown::default()
            },
            ..Shown::default()
        };
        assert!(!Protections::of(&healthy, &installed).has_failed);
        for failed in [
            FailedServos {
                roll: true,
                ..FailedServos::default()
            },
            FailedServos {
                pitch: true,
                ..FailedServos::default()
            },
        ] {
            let shown = Shown {
                servos: ServosShown {
                    test: ServoTest::Passed,
                    failed,
                    ..ServosShown::default()
                },
                ..Shown::default()
            };
            assert!(Protections::of(&shown, &installed).has_failed, "{failed:?}");
        }
    }
}
