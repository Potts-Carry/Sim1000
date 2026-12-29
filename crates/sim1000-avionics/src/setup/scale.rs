// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The scale that the crew chooses for the course from the satellites.

use serde::{Deserialize, Serialize};

/// How wide it may be: 02177-03b#s2-1-changing-the-selected-gps-cdi-setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum ScaleChoice {
    /// It goes by the phase of the flight alone.
    #[default]
    Automatic,
    /// Two nautical miles at the second dot, where the phase has no narrower one.
    Two,
    /// One nautical mile.
    One,
    /// Three tenths of a nautical mile.
    ThreeTenths,
}

impl ScaleChoice {
    /// The deviation at the second dot, nautical miles. None: the phase of the flight says it.
    #[must_use]
    pub const fn full_nm(self) -> Option<f64> {
        match self {
            Self::Automatic => None,
            Self::Two => Some(2.0),
            Self::One => Some(1.0),
            Self::ThreeTenths => Some(0.3),
        }
    }
}
