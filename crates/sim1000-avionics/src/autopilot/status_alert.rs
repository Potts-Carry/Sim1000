// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What is wrong with the servos and the unit of the autopilot. There is room for one alert.

use avionics_afcs::shown::{Nose, ServoTest, ServosShown, TrimShown};
use avionics_base::legs::Side;
use avionics_base::readings::Axis;

/// An alert. Of two that hold the one that stands further below in this list is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum StatusAlert {
    /// The roll servo has to hold the ailerons to the right all the time.
    AileronRight,
    /// It has to hold them to the left.
    AileronLeft,
    /// The pitch servo has to hold the elevator down all the time.
    ElevatorDown,
    /// It has to hold it up.
    ElevatorUp,
    /// The roll servo has failed.
    Roll,
    /// The pitch trim does not run, or its switch is stuck.
    Trim,
    /// The pitch servo has failed.
    Pitch,
    /// The unit of the autopilot has failed.
    System,
    /// The servos are tested.
    Tested,
    /// They have failed the test.
    TestFailed,
}

impl StatusAlert {
    /// Every one, from the lightest to the heaviest.
    pub const ALL: [Self; 10] = [
        Self::AileronRight,
        Self::AileronLeft,
        Self::ElevatorDown,
        Self::ElevatorUp,
        Self::Roll,
        Self::Trim,
        Self::Pitch,
        Self::System,
        Self::Tested,
        Self::TestFailed,
    ];

    /// The heaviest that holds.
    pub(super) fn of(servos: &ServosShown) -> Option<Self> {
        Self::ALL
            .into_iter()
            .rev()
            .find(|alert| alert.holds(servos))
    }

    fn holds(self, servos: &ServosShown) -> bool {
        match self {
            Self::AileronRight => servos.roll_effort == Some(Side::Right),
            Self::AileronLeft => servos.roll_effort == Some(Side::Left),
            Self::ElevatorDown => servos.pitch_effort == Some(Nose::Down),
            Self::ElevatorUp => servos.pitch_effort == Some(Nose::Up),
            Self::Roll => servos.has_failed(Axis::Roll),
            Self::Trim => servos.trim != TrimShown::Works,
            Self::Pitch => servos.has_failed(Axis::Pitch),
            Self::System => servos.has_system_failed,
            Self::Tested => servos.test == ServoTest::Runs,
            Self::TestFailed => servos.test == ServoTest::Failed,
        }
    }
}
