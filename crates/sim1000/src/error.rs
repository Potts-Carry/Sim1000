// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Why a screen cannot be drawn.

use avionics_scales::scales::{ScalesError, TooManyMarks};
use sim_glass::GlassError;
use sim1000_avionics::gauges::{Gauge, GaugesError};

/// Why a screen cannot be drawn.
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum FaceError {
    /// The letters in the build cannot be read, or a scene is refused.
    #[error(transparent)]
    Glass(#[from] GlassError),
    /// The table of the scales cannot be read.
    #[error(transparent)]
    Scales(#[from] ScalesError),
    /// An instrument cannot draw all the marks in its view.
    #[error(transparent)]
    Marks(#[from] TooManyMarks),
    /// The table of the engine gauges cannot be used.
    #[error(transparent)]
    Gauges(#[from] GaugesError),
    /// The table of the engine gauges has no scale for one.
    #[error("the gauge {0:?} has no scale")]
    NoGauge(Gauge),
}
