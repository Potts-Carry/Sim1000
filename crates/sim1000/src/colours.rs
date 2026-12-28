// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The colours of the flight instruments.
//!
//! They are derived: measured in 02177-03b#fig-2-3, those of the tapes in #fig-5-83, those of the
//! compass in #fig-2-16 and #fig-2-20, that of the chevrons in #fig-2-53 and those of the bars in
//! #fig-4-1. What the figures show a little dulled, as white and black, has its full value here.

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
/// The ground of a tape and of a scale, through which sky and ground are seen. Chosen so that
/// the ground has its measured colour in a drawn picture; over the sky the original is a brighter blue.
pub const STRIP: Rgba8 = Rgba8::rgba(0, 41, 50, 115);
/// The thin line round it.
pub const RIM: Rgba8 = Rgba8::rgba(255, 255, 255, 70);
/// The figures of a tape, which are not as bright as those in its pointer.
pub const FIGURES: Rgba8 = Rgba8::rgba(255, 255, 255, 215);
/// The pointers.
pub const POINTER: Rgba8 = Rgba8::rgb(38, 42, 45);
/// Between the two lines of the pointer for the second radio.
pub const IN_POINTER: Rgba8 = Rgba8::rgb(38, 72, 32);
/// The box with the name of the unit, which stands on the tape and hides its figures.
pub const NAME: Rgba8 = Rgba8::rgb(46, 46, 46);
/// The box below a tape.
pub const BOX: Rgba8 = Rgba8::rgba(38, 43, 48, 222);
/// The ground of the compass and of the scale of the turn, chosen as that of the tapes is.
pub const CARD: Rgba8 = Rgba8::rgba(0, 59, 66, 94);
/// What comes from the navigation by satellite, and what lies ahead.
pub const MAGENTA: Rgba8 = Rgba8::rgb(156, 110, 176);
/// What the crew sets, and the names of units.
pub const CYAN: Rgba8 = Rgba8::rgb(155, 214, 212);
/// The radio in use.
pub const GREEN: Rgba8 = Rgba8::rgb(128, 196, 88);
/// The bands of the engine gauges, as those of 02177-03b#fig-3-3: normal.
pub const GAUGE_GREEN: Rgba8 = Rgba8::rgb(63, 183, 73);
/// Caution.
pub const GAUGE_AMBER: Rgba8 = Rgba8::rgb(243, 236, 40);
/// Warning.
pub const GAUGE_RED: Rgba8 = Rgba8::rgb(232, 28, 37);
/// The ranges of the airspeed, measured in 02177-03b#fig-2-5, and the amber in #fig-2-53: too low or
/// too high, and the pointer from the never exceed speed on.
pub const RANGE_RED: Rgba8 = Rgba8::rgb(241, 68, 34);
/// Normal flight.
pub const RANGE_GREEN: Rgba8 = Rgba8::rgb(76, 131, 60);
/// Caution.
pub const RANGE_AMBER: Rgba8 = Rgba8::rgb(251, 216, 80);
/// What is not certain.
pub const AMBER: Rgba8 = Rgba8::rgb(250, 224, 74);
/// The ground of the sign that the position from the satellites is there again, measured in
/// 02177-03b#fig-2-52.
pub const INTEGRITY: Rgba8 = Rgba8::rgb(55, 57, 54);
/// A frequency that no knob changes now.
pub const IDLE: Rgba8 = Rgba8::rgb(118, 116, 118);
/// The names of the figures in a bar.
pub const LABEL: Rgba8 = Rgba8::rgb(184, 192, 195);
/// The ground of a bar at the top of the screen, from its upper edge to its lower one.
pub const BAR_TOP: Rgba8 = Rgba8::rgb(43, 48, 52);
/// The same at the lower edge.
pub const BAR_LOW: Rgba8 = Rgba8::rgb(51, 62, 72);
/// The thin line round a bar.
pub const BAR_EDGE: Rgba8 = Rgba8::rgb(120, 146, 160);
/// The thin lines in it.
pub const BAR_LINE: Rgba8 = Rgba8::rgb(150, 160, 165);
/// The line beside the numbers of the radios, which is hardly seen.
pub const BAR_SPLIT: Rgba8 = Rgba8::rgb(66, 75, 81);

/// A field whose value is lost: 02177-03b#tab-1-1.
pub const LOST: CrossedOut = CrossedOut {
    tint: Rgba8::rgb(64, 0, 0),
    cross: Rgba8::rgb(255, 0, 0),
    width: 1.5,
};
