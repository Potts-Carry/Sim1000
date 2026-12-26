// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The screens of the panel.

/// A screen of the panel. The simulator shows on it the picture that the avionics give for its name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Screen {
    /// The name by which the avionics give a picture for it.
    pub name: &'static str,
    /// Width and height of that picture, pixels.
    pub pixels: [u32; 2],
}

/// The display in front of the pilot.
pub const FLIGHT_DISPLAY: Screen = Screen {
    name: "flight_display",
    pixels: [1024, 768],
};

/// The display in the middle of the panel.
pub const MULTI_FUNCTION_DISPLAY: Screen = Screen {
    name: "multi_function_display",
    pixels: [1024, 768],
};

/// The standby instrument, below and between the two. Nothing draws on it yet, so it is dark.
pub const STANDBY_INSTRUMENT: Screen = Screen {
    name: "standby_instrument",
    pixels: [480, 480],
};
