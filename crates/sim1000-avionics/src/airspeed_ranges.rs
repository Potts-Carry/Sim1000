// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The speeds at which the coloured ranges of the airspeed begin and end.
//!
//! They belong to an aircraft and not to this deck.

/// Where the ranges lie, as indicated airspeeds in knots, each above the one before it. The ranges of the
/// flaps and of normal flight cover each other in part.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AirspeedRanges {
    /// Up to here the airspeed is too low. The flaps may be down from here on.
    pub low_to: f32,
    /// Normal flight begins.
    pub normal_from: f32,
    /// The flaps may not be down any more.
    pub flaps_to: f32,
    /// Normal flight ends, and the range of caution begins.
    pub caution_from: f32,
    /// The speed that is never exceeded. From here on the pointer is red.
    pub never_exceed: f32,
}

/// The ranges of the 172S.
pub const OF_172S: AirspeedRanges = AirspeedRanges {
    low_to: 40.0,
    normal_from: 48.0,
    flaps_to: 85.0,
    caution_from: 129.0,
    never_exceed: 163.0,
};
