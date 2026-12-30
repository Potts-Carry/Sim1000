// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Circular standby attitude, airspeed, altitude, and heading face (`SYS-379`–`SYS-404`).

mod attitude;
mod heading;
mod overlays;
mod tapes;
#[cfg(test)]
mod tests;

use sim_glass::{
    Canvas, CanvasBuffers, Faces, Keep, LayerId, Point, Rect, Rgba8, SceneSlot, Sheet, UnitFrame,
    pt,
};
use sim1000_avionics::flight_display::standby::StandbyShown;
use sim1000_avionics::flight_display::standby::battery::PowerState;

use crate::FaceError;
use crate::colours::BLACK;

/// Logical size of the circular standby instrument canvas.
pub const STANDBY_SIZE: [u32; 2] = [480, 480];
/// Centre of the circular dial.
pub(super) const CENTRE: Point = pt(240.0, 240.0);
/// Inner radius of the visible circular screen.
pub(super) const RADIUS: f32 = 228.0;
/// Full square viewport.
pub(super) const FULL: Rect = Rect::new(0.0, 0.0, 480.0, 480.0);
/// Metallic rim colour around the circular bezel.
const BEZEL_RIM: Rgba8 = Rgba8::rgb(82, 86, 90);
/// Outer dark grey edge inside the rim.
const BEZEL_MASK: Rgba8 = Rgba8::rgb(12, 12, 14);

/// Draws the standalone circular standby instrument from a [`StandbyShown`] snapshot.
#[derive(Debug, Clone)]
pub struct StandbyFace {
    buffers: CanvasBuffers,
}

impl StandbyFace {
    /// Creates a standby face ready to render.
    pub fn new() -> Result<Self, FaceError> {
        Ok(Self {
            buffers: CanvasBuffers::new(Faces::load()?),
        })
    }

    /// Renders `shown` into a `480 x 480` logical unit frame.
    pub fn frame(&mut self, shown: &StandbyShown) -> Result<UnitFrame, FaceError> {
        let scene = self.buffers.scene(|canvas| draw(canvas, shown))?;
        let slot = SceneSlot {
            rect: FULL,
            scene,
            keep: Keep::Always,
        };
        Ok(UnitFrame {
            size: STANDBY_SIZE,
            brightness: f32::from(shown.backlight.effective_pct()) / 100.0,
            sheets: [
                Sheet {
                    maps: Vec::new(),
                    scenes: vec![slot],
                },
                Sheet::default(),
            ],
        })
    }
}

fn draw(canvas: &mut Canvas<'_>, shown: &StandbyShown) {
    canvas.layer(LayerId::Background);
    canvas.fill(FULL, BLACK);
    if shown.power == PowerState::Off {
        canvas.ring(CENTRE, RADIUS + 4.0, 2.0, BEZEL_RIM);
        return;
    }
    canvas.clipped(FULL, |canvas| {
        attitude::draw(canvas, shown);
        tapes::draw_airspeed(canvas, shown);
        tapes::draw_altitude(canvas, shown);
        heading::draw(canvas, shown);
        overlays::draw_flags_and_badges(canvas, shown);
        overlays::draw_menu(canvas, shown);
        overlays::draw_power_lost(canvas, shown);
    });
    // Mask corners outside the circular glass with a solid black bezel ring.
    canvas.layer(LayerId::Annunciation);
    canvas.ring(CENTRE, RADIUS + 120.0, 240.0, BEZEL_MASK);
    canvas.ring(CENTRE, RADIUS + 2.0, 3.0, BEZEL_RIM);
}
