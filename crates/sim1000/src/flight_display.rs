// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The flight display.

mod airspeed;
mod altitude;
mod attitude;
mod bar;
mod compass;
mod navigation_status;
mod radios;
mod softkeys;
mod tape;
mod vertical_speed;

use sim_glass::{
    Canvas, CanvasBuffers, Faces, Keep, LayerId, Point, Rect, SceneSlot, Sheet, UnitFrame, pt,
};
use sim1000_avionics::flight_display::FlightDisplay;
use sim1000_avionics::scales::{Scale, scales};

use crate::FaceError;
use crate::colours::{BLACK, LOST};

/// Units of the original screen, across and down. Derived: no original gives a number, but the pictures
/// of a whole screen in 02177-03b#fig-4-1 and #fig-5-83 have this many pixels.
const SIZE: [u32; 2] = [1024, 768];
/// The whole screen.
const SCREEN: Rect = Rect::new(0.0, 0.0, SIZE[0] as f32, SIZE[1] as f32);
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
        let ground = self.buffers.scene(|canvas| {
            canvas.layer(LayerId::Background);
            canvas.fill(SCREEN, BLACK);
        })?;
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
        let [navigation, status, talking, softkeys] = self.bars(shown)?;
        let slot = |scene| SceneSlot {
            rect: SCREEN,
            scene,
            keep: Keep::Always,
        };
        let instruments = Sheet {
            maps: Vec::new(),
            scenes: [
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
            ]
            .map(slot)
            .into(),
        };
        Ok(UnitFrame {
            size: SIZE,
            brightness: 1.0,
            sheets: [instruments, Sheet::default()],
        })
    }

    /// The scenes of the bars at the top, from the left, and that of the softkeys.
    fn bars(&mut self, shown: &FlightDisplay) -> Result<[Vec<u8>; 4], FaceError> {
        let buffers = &mut self.buffers;
        Ok([
            instrument(buffers, radios::NAV_FIELD, |canvas| {
                radios::navigation(canvas, &shown.navigation_radios);
                Ok(())
            })?,
            instrument(buffers, navigation_status::FIELD, |canvas| {
                navigation_status::draw(canvas, &shown.navigation);
                Ok(())
            })?,
            instrument(buffers, radios::COM_FIELD, |canvas| {
                radios::talking(canvas, &shown.com_radios);
                Ok(())
            })?,
            instrument(buffers, softkeys::FIELD, |canvas| {
                softkeys::draw(canvas, &shown.softkeys);
                Ok(())
            })?,
        ])
    }
}

/// The scene of one instrument, or its crossed-out `field` when it cannot be drawn. Nothing of what was
/// drawn before the error is left.
fn instrument(
    buffers: &mut CanvasBuffers,
    field: Rect,
    draw: impl FnOnce(&mut Canvas<'_>) -> Result<(), FaceError>,
) -> Result<Vec<u8>, FaceError> {
    let mut drawn = Ok(());
    let scene = buffers.scene(|canvas| drawn = draw(canvas));
    if let (Ok(()), Ok(scene)) = (drawn, scene) {
        return Ok(scene);
    }
    let crossed = buffers.scene(|canvas| {
        canvas.layer(LayerId::Attitude);
        LOST.field(canvas, field);
        LOST.cross(canvas, field);
    })?;
    Ok(crossed)
}

#[cfg(test)]
mod tests;
