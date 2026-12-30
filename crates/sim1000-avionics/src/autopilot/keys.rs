// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The keys for the autopilot on the bezels of the displays.

/// One of the keys that only a bezel for an autopilot has, by what stands on it. Both displays have all of them, and
/// they do the same on both.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AutopilotKey {
    /// `AP`: the autopilot together with the flight director.
    Autopilot,
    /// `FD`: the flight director alone.
    Director,
    /// `HDG`: along the selected heading.
    Heading,
    /// `ALT`: at the present altitude.
    Altitude,
    /// `NAV`: along the course of the source.
    Navigation,
    /// `VNV`: along the vertical path of the flight plan.
    VerticalNavigation,
    /// `APR`: along an approach.
    Approach,
    /// `BC`: along the back course of a localizer.
    BackCourse,
    /// `VS`: at a vertical speed.
    VerticalSpeed,
    /// `NOSE UP`: moves what the pitch is held to by one step up.
    NoseUp,
    /// `FLC`: at an airspeed to the selected altitude.
    LevelChange,
    /// `NOSE DN`: moves the same by one step down.
    NoseDown,
}

impl AutopilotKey {
    /// All of them, as they stand on the bezel: line by line, from the left.
    pub const ALL: [Self; 12] = [
        Self::Autopilot,
        Self::Director,
        Self::Heading,
        Self::Altitude,
        Self::Navigation,
        Self::VerticalNavigation,
        Self::Approach,
        Self::BackCourse,
        Self::VerticalSpeed,
        Self::NoseUp,
        Self::LevelChange,
        Self::NoseDown,
    ];
}
