// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The flight display.

mod airspeed;
mod altitude;
mod attitude;
mod compass;
mod navigation_status;
mod tape;
mod vertical_speed;

use sim_glass::{CanvasBuffers, Faces, Point, UnitFrame, pt};
use sim1000_avionics::flight_display::FlightDisplay;
use sim1000_avionics::scales::{Scale, scales};

use crate::screen::{edges, frame, ground, instrument};
use crate::{FaceError, softkeys};

/// Where the nose points: the horizon passes here in level flight. The pointers of the tapes stand as
/// high. Derived: measured in 02177-03b#fig-5-83, to about half a unit.
const NOSE: Point = pt(460.0, 285.0);

/// The marks of every scale.
type Scales = glass_instruments::Scales<Scale>;

/// Draws the flight display. What it holds is the memory it draws in and the marks of the scales; what
/// it draws comes from the state alone.
#[derive(Debug, Clone)]
pub struct FlightFace {
    buffers: CanvasBuffers,
    scales: Scales,
}

impl FlightFace {
    /// A face that is ready to draw. It fails when the letters or the scales in the build cannot be read.
    pub fn new() -> Result<Self, FaceError> {
        Ok(Self {
            buffers: CanvasBuffers::new(Faces::load()?),
            scales: scales()?.collect::<Result<_, _>>()?,
        })
    }

    /// The softkey whose label is at `at`, in units of the original screen; counted from the left and from
    /// one. It is there whether the key has a label or not.
    #[must_use]
    pub fn softkey_at(at: Point) -> Option<u8> {
        softkeys::slot_at(at)
    }

    /// The picture of `shown`, in units of the original screen. How many pixels a unit has is the
    /// host's choice.
    ///
    /// Each instrument has a scene of its own. One that cannot be drawn is crossed out, and the others
    /// are there. There is an error only when not even the cross can be drawn.
    pub fn frame(&mut self, shown: &FlightDisplay) -> Result<UnitFrame, FaceError> {
        let scales = &self.scales;
        let ground = ground(&mut self.buffers)?;
        let attitude = instrument(&mut self.buffers, attitude::FIELD, |canvas| {
            attitude::draw(canvas, scales, &shown.attitude)
        })?;
        let airspeed = instrument(&mut self.buffers, airspeed::FIELD, |canvas| {
            airspeed::draw(canvas, scales, shown.airspeed)
        })?;
        let altitude = instrument(&mut self.buffers, altitude::FIELD, |canvas| {
            let shown = altitude::Shown {
                altitude: shown.altitude,
                setting: shown.altimeter,
                unit: shown.height_unit,
            };
            altitude::draw(canvas, scales, &shown)
        })?;
        let unit = shown.height_unit;
        let field = vertical_speed::field(unit);
        let vertical_speed = instrument(&mut self.buffers, field, |canvas| {
            vertical_speed::draw(canvas, scales, unit, shown.vertical_speed)
        })?;
        let compass = instrument(&mut self.buffers, compass::FIELD, |canvas| {
            let shown = compass::Shown {
                heading: shown.heading,
                track: shown.track,
                turn: shown.attitude.turn,
            };
            compass::draw(canvas, scales, &shown)
        })?;
        let status = instrument(&mut self.buffers, navigation_status::FIELD, |canvas| {
            navigation_status::draw(canvas, &shown.navigation);
            Ok(())
        })?;
        let [navigation, talking, softkeys] = edges(
            &mut self.buffers,
            &shown.navigation_radios,
            &shown.com_radios,
            &shown.softkeys,
        )?;
        Ok(frame([
            ground,
            attitude,
            airspeed,
            altitude,
            vertical_speed,
            compass,
            navigation,
            status,
            talking,
            softkeys,
        ]))
    }
}

#[cfg(test)]
mod tests;
