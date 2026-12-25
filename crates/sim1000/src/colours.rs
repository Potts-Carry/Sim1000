// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The colours of the flight instruments.
//!
//! They are derived: measured in 02177-03b#fig-2-3, that of the chevrons in #fig-2-53. What the figures
//! show a little dulled, as white and black, has its full value here.

use glass_instruments::CrossedOut;
use sim_glass::Rgba8;

/// Lines, figures and symbols.
pub const WHITE: Rgba8 = Rgba8::rgb(255, 255, 255);
/// Edges, and a screen on which nothing is drawn.
pub const BLACK: Rgba8 = Rgba8::rgb(0, 0, 0);
/// The sky well above the horizon.
pub const SKY: Rgba8 = Rgba8::rgb(24, 96, 176);
/// The sky at the horizon.
pub const SKY_LOW: Rgba8 = Rgba8::rgb(70, 110, 180);
/// The ground, which is the same all over.
pub const GROUND: Rgba8 = Rgba8::rgb(101, 67, 32);
/// The symbol of the aircraft where light falls on it.
pub const YELLOW: Rgba8 = Rgba8::rgb(250, 221, 85);
/// Its shaded side.
pub const SHADED: Rgba8 = Rgba8::rgb(156, 133, 65);
/// The chevrons at a steep pitch.
pub const CHEVRON: Rgba8 = Rgba8::rgb(240, 72, 42);

/// A field whose value is lost: 02177-03b#tab-1-1.
pub const LOST: CrossedOut = CrossedOut {
    tint: Rgba8::rgb(64, 0, 0),
    cross: Rgba8::rgb(255, 0, 0),
    width: 1.5,
};
