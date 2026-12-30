// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The colours of the flight instruments, as the screen itself has them.
//!
//! The figures of 02177-03b show others: they went through the colours of a printing press, which has neither
//! pure colours nor a true black, and many colours of the screen look alike in them. So these are derived:
//! measured in pictures of the screen that were never printed, 02765-04r3#fig-7-3 and #fig-9-3 among them. What
//! lets the picture through was worked out from the few figures that kept their black. The original mixes the
//! values themselves and a canvas mixes light, so a black paint has here what gives the same over sky and ground.
//! One that is not black gives the same over the ground, and is up to 30 steps of 255 off over the high sky.
//!
//! Where the pictures leave a doubt, it stands behind the word `Uncertain`, with what else it could be. The
//! screen of a real unit was never measured, so none of these says how it looks under light.

use glass_instruments::CrossedOut;
use sim_glass::Rgba8;

/// Lines, figures and symbols.
pub const WHITE: Rgba8 = Rgba8::rgb(255, 255, 255);
/// Edges, and a screen on which nothing is drawn.
pub const BLACK: Rgba8 = Rgba8::rgb(0, 0, 0);
/// The sky well above the horizon. Uncertain: the pictures have two blues. Both with the layout of this aircraft
/// have this one, and 02765-04r3#fig-7-3 and #fig-9-3 have (0, 51, 255).
pub const SKY: Rgba8 = Rgba8::rgb(0, 77, 255);
/// The sky at the horizon. Uncertain: worked out from one picture as printed.
pub const SKY_LOW: Rgba8 = Rgba8::rgb(70, 100, 232);
/// The ground, which is the same all over. Uncertain: it is so with the layout of this aircraft, but some
/// other pictures run from (157, 93, 3) at the horizon to this.
pub const GROUND: Rgba8 = Rgba8::rgb(84, 53, 9);
/// The symbol of the aircraft where light falls on it.
pub const YELLOW: Rgba8 = Rgba8::rgb(255, 255, 0);
/// Its shaded side.
pub const SHADED: Rgba8 = Rgba8::rgb(151, 140, 0);
/// The chevrons at a steep pitch.
pub const CHEVRON: Rgba8 = Rgba8::rgb(255, 0, 0);
/// The ground of a scale, through which sky and ground are seen. That of a tape is this in its middle parts.
pub const STRIP: Rgba8 = Rgba8::rgba(0, 0, 0, 135);
/// The thin line round it, as it is beside the pointer.
pub const RIM: Rgba8 = Rgba8::rgba(106, 106, 106, 220);
/// The ground of the scale of a deviation, which is darker than that of a tape.
pub const SCALE: Rgba8 = Rgba8::rgba(0, 0, 0, 172);
/// The figures of a tape, which are not as bright as those in its pointer.
pub const FIGURES: Rgba8 = Rgba8::rgba(255, 255, 255, 164);
/// The pointers.
pub const POINTER: Rgba8 = Rgba8::rgb(0, 0, 0);
/// Between the two lines of the pointer for the second radio. Uncertain: worked out from the figure as
/// printed, where so narrow a gap takes something of the lines on both sides.
pub const IN_POINTER: Rgba8 = Rgba8::rgb(0, 70, 0);
/// The box with the name of the unit, which stands on the tape and hides its figures. Uncertain: the original
/// lets a little of the picture through; this is how it looks there over the ground.
pub const NAME: Rgba8 = Rgba8::rgb(17, 14, 9);
/// The box below a tape.
pub const BOX: Rgba8 = Rgba8::rgba(6, 6, 6, 248);
/// The ground of the compass and of the scale of the turn, through which the picture is seen.
pub const CARD: Rgba8 = Rgba8::rgba(26, 26, 26, 124);
/// What comes from the navigation by satellite, and what lies ahead.
pub const MAGENTA: Rgba8 = Rgba8::rgb(255, 0, 255);
/// What the crew sets, and the names of units.
pub const CYAN: Rgba8 = Rgba8::rgb(0, 255, 255);
/// The pencil beside an altitude that the crew has given. Uncertain: worked out from 02177-03b#fig-5-55 as printed,
/// and no picture of the screen itself shows it.
pub const PENCIL: Rgba8 = Rgba8::rgb(162, 224, 255);
/// The dark side of it. Uncertain for the same reason: it could also be (127, 160, 193) or (87, 119, 132).
pub const PENCIL_RING: Rgba8 = Rgba8::rgb(40, 90, 120);
/// The radio in use.
pub const GREEN: Rgba8 = Rgba8::rgb(0, 255, 0);
/// The bands of the engine gauges: normal.
pub const GAUGE_GREEN: Rgba8 = Rgba8::rgb(0, 201, 0);
/// Caution.
pub const GAUGE_AMBER: Rgba8 = Rgba8::rgb(255, 255, 0);
/// Warning.
pub const GAUGE_RED: Rgba8 = Rgba8::rgb(255, 0, 0);
/// The ranges of the airspeed: too low or too high, and the pointer from the never exceed speed on.
pub const RANGE_RED: Rgba8 = Rgba8::rgb(255, 0, 0);
/// Normal flight.
pub const RANGE_GREEN: Rgba8 = Rgba8::rgb(0, 128, 0);
/// Caution.
pub const RANGE_AMBER: Rgba8 = Rgba8::rgb(255, 255, 0);
/// What is not certain.
pub const AMBER: Rgba8 = Rgba8::rgb(255, 255, 0);
/// The ground of the small boxes in the picture: the wind, the selected heading and course, and the sign that
/// the position from the satellites is there again.
pub const SIGN: Rgba8 = Rgba8::rgba(3, 25, 27, 218);
/// A frequency that no knob changes now.
pub const IDLE: Rgba8 = Rgba8::rgb(126, 126, 134);
/// The names of the figures in a bar.
pub const LABEL: Rgba8 = Rgba8::rgb(192, 192, 192);
/// The ground of a bar at the top of the screen, from its upper edge to its lower one.
pub const BAR_TOP: Rgba8 = Rgba8::rgb(14, 16, 22);
/// The same at the lower edge.
pub const BAR_LOW: Rgba8 = Rgba8::rgb(28, 39, 50);
/// The thin line round a bar.
pub const BAR_EDGE: Rgba8 = Rgba8::rgb(100, 101, 101);
/// The thin lines from side to side in it.
pub const BAR_LINE: Rgba8 = Rgba8::rgb(200, 200, 200);
/// The upright ones.
pub const BAR_UPRIGHT: Rgba8 = Rgba8::rgb(158, 158, 159);
/// The line beside the numbers of the radios, which is hardly seen.
pub const BAR_SPLIT: Rgba8 = Rgba8::rgb(47, 51, 59);
/// The bar under the label of a softkey that is on. Uncertain: measured in one picture, to about 16 in each
/// of the three values.
pub const KEY_ON: Rgba8 = Rgba8::rgb(72, 214, 26);
/// The pointers of the bearings. Uncertain: worked out from one figure as printed. It could also be `CYAN`
/// in lines thinner than a pixel.
pub const BEARING: Rgba8 = Rgba8::rgb(40, 170, 160);
/// A waypoint of the crew. Uncertain: worked out from one figure as printed.
pub const ORANGE: Rgba8 = Rgba8::rgb(255, 128, 0);
/// The disc of the sign that there is more to say. Uncertain: as printed, since no picture of the screen
/// shows it. A light grey changes little in print.
pub const MORE: Rgba8 = Rgba8::rgb(210, 216, 224);
/// The letter on that disc. Uncertain: worked out from one figure as printed.
pub const MORE_LETTER: Rgba8 = Rgba8::rgb(18, 38, 138);

/// A field whose value is lost: 02177-03b#tab-1-1.
pub const LOST: CrossedOut = CrossedOut {
    tint: Rgba8::rgb(64, 0, 0),
    cross: Rgba8::rgb(255, 0, 0),
    width: 1.5,
};
