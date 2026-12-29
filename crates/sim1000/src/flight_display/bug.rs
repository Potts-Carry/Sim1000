// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The mark of a value that the crew or the autopilot has chosen, on a scale and beside its figures.

use sim_glass::{Canvas, Rgba8, pt};

/// A bug: its straight side, the side at which its notch opens, how far that goes in, and half the height of
/// both.
pub(super) struct Bug {
    pub(super) back: f32,
    pub(super) open: f32,
    pub(super) tip: f32,
    pub(super) half: f32,
    pub(super) notch: f32,
}

impl Bug {
    /// Draws it with its middle at the height `y`.
    pub(super) fn draw(&self, canvas: &mut Canvas<'_>, y: f32, colour: Rgba8) {
        for side in [-1.0, 1.0] {
            let corners = [
                pt(self.tip, y),
                pt(self.open, y + side * self.notch),
                pt(self.open, y + side * self.half),
                pt(self.back, y + side * self.half),
                pt(self.back, y),
            ];
            canvas.polygon(&corners, colour);
        }
    }
}
