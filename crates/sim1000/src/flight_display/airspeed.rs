// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The tape of the airspeed.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-5-83, which has the original size, to about
//! half a unit. What is assumed says so.

use avionics_base::readings::Knots;
use avionics_scales::rolling::Counter;
use glass_instruments::{Outer, plate};
use sim_glass::{Canvas, FaceId, LayerId, Rect, Text, pt};
use sim1000_avionics::airspeed_ranges::OF_172S;
use sim1000_avionics::autopilot::AirspeedSign;
use sim1000_avionics::flight_display::FlightDisplay;
use sim1000_avionics::scales::Scale;

use super::Scales;
use super::tape::{self, HEIGHT, Pointer, TOP, Tape};
use crate::FaceError;
use crate::colours::{self, AMBER, FIGURES, RANGE_RED, RIM, WHITE};

mod flags;
mod kept;
mod ranges;
mod trend;

/// The tape, which is also what is crossed out without an airspeed: 02177-03b#tab-1-1.
pub(super) const FIELD: Rect = Rect::new(154.5, TOP, 86.0, HEIGHT);
const TAPE: Tape = Tape {
    scale: Scale::Airspeed,
    field: FIELD,
    foot: 239.5,
    major: 222.0,
    minor: 230.0,
};
const POINTER: Pointer = Pointer {
    main: [159.5, 205.5],
    end: 227.5,
    tip: 236.7,
    beside: 196.3,
    rest: (215.3, Text::new(FaceId::Regular, 22.0, WHITE)),
    next: 29.7,
};
/// Radius of the round corner.
const ROUND: f32 = 14.0;
/// The figures of the tape: their right end, and how wide each is.
const RIGHT: f32 = 213.3;
const WIDE: f32 = 14.6;
/// The lowest speed that is indicated.
const LEAST: f64 = 20.0;
/// Where the crossed-out tape stands: the lowest speed at which the whole of it has ticks.
const REST: f32 = 50.0;

/// Draws the airspeed, or what stands in its place.
pub(super) fn draw(
    canvas: &mut Canvas<'_>,
    scales: &Scales,
    shown: &FlightDisplay,
) -> Result<(), FaceError> {
    canvas.layer(LayerId::Tapes);
    if let Some(sign) = shown.autopilot.airspeed {
        kept::above(canvas, sign);
    }
    let speed = shown.airspeed.valid().map(|speed| speed.0);
    // A speed for which the counter has too few wheels is no speed of this aircraft.
    let counted = speed.and_then(|speed| Some((speed, Counter::<2>::of(speed, 1.0, 10)?)));
    let Some((speed, counter)) = counted else {
        return TAPE.lost(canvas, scales, REST);
    };
    // The box of the airspeed that is kept has the corner in the place of the tape.
    let has_box = matches!(shown.autopilot.airspeed, Some(AirspeedSign::Kept(_)));
    let strip = plate(FIELD, Outer::Left, ROUND, [!has_box, false]);
    tape::ground(canvas, FIELD, (!has_box).then_some(ROUND));
    canvas.outline(&strip, 1.0, RIM);
    let style = Text::new(FaceId::Regular, 17.5, FIGURES)
        .in_cells(WIDE)
        .right();
    let now = speed.max(LEAST) as f32;
    ranges::draw(canvas, scales, now);
    TAPE.ticks(canvas, scales, now, WHITE)?;
    TAPE.figures(canvas, scales, now, |canvas, y, value| {
        canvas.text(pt(RIGHT, y), style, &format!("{value}"));
    })?;
    if let Some(there) = shown.autopilot.kept_airspeed() {
        kept::bug(canvas, TAPE.held(scales, now, there as f32));
    }
    let never = f64::from(OF_172S.never_exceed);
    let ground = if speed < never {
        colours::POINTER
    } else {
        RANGE_RED
    };
    POINTER.body(canvas, ground);
    if speed < LEAST {
        // Assumed: the guide says where the indication begins and not what the pointer holds before.
        let style = Text::new(FaceId::Regular, 22.0, WHITE);
        canvas.text(pt(193.5, super::NOSE.y), style, "---");
        flags::list(canvas, &shown.settings.speeds);
        return Ok(());
    }
    if let Some(Knots(faster)) = shown.airspeed_trend {
        // Below its beginning the scale has no place for a speed.
        let there = (speed + faster).max(LEAST) as f32;
        let [from, to] = [now, there].map(|speed| TAPE.held(scales, now, speed));
        trend::draw(canvas, from, to);
    }
    flags::draw(canvas, scales, now, &shown.settings.speeds);
    let soon = shown
        .airspeed_trend
        .map_or(speed, |Knots(faster)| speed + faster);
    let figures = if speed < never && soon >= never {
        AMBER
    } else {
        WHITE
    };
    POINTER.count(canvas, [ground, figures], &counter, false, |figure| {
        figure.to_string()
    });
    Ok(())
}

#[cfg(test)]
mod tests;
