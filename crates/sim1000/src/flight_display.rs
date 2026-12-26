// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The flight display.

mod airspeed;
mod alerts;
mod altitude;
mod attitude;
mod compass;
mod navigation_status;
mod speeds;
mod tape;
mod transponder;
mod vertical_speed;

use sim_glass::{CanvasBuffers, Faces, Point, UnitFrame, pt};
use sim1000_avionics::flight_display::FlightDisplay;
use sim1000_avionics::scales::{Scale, scales};

use crate::FaceError;
use crate::screen::{edges, frame, ground, instrument};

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
        let speeds = instrument(&mut self.buffers, speeds::FIELD, |canvas| {
            speeds::draw(canvas, shown.ground_speed, shown.true_airspeed);
            Ok(())
        })?;
        let altitude = instrument(&mut self.buffers, altitude::FIELD, |canvas| {
            let shown = altitude::Shown {
                altitude: shown.altitude,
                setting: shown.altimeter,
                unit: shown.height_unit,
                has_other_unit: shown.has_other_unit,
                selected: shown.selected_altitude,
                glideslope: shown.glideslope,
                marker: shown.marker,
                vertical_speed: shown.vertical_speed,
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
                selected: shown.selected_heading,
                track: shown.track,
                course: shown.course,
                bearings: shown.bearings,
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
        let transponder = instrument(&mut self.buffers, transponder::FIELD, |canvas| {
            transponder::draw(canvas, shown.transponder.as_ref());
            Ok(())
        })?;
        let mut scenes = vec![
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
            speeds,
            transponder,
        ];
        if let Some(window) = &shown.alerts {
            scenes.push(instrument(&mut self.buffers, alerts::FIELD, |canvas| {
                alerts::draw(canvas, window);
                Ok(())
            })?);
        }
        Ok(frame(scenes))
    }
}

#[cfg(test)]
mod tests;
