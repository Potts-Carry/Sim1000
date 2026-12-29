// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window with the procedures in the lower right corner.
//!
//! No figure shows it on this display. It has the six options of the other one, spread over its height. Basis of
//! that, and of its letters: assumed.

use sim_glass::{Canvas, FaceId, Text};
use sim1000_avionics::procedures::{ProceduresWindow, TITLE};

use super::corner::{self, FIELD};
use super::plan_window::ASKED;
use crate::colours::WHITE;
use crate::procedures::{self, Options};

const OPTIONS: Options = Options {
    left: FIELD.x + 13.0,
    first: FIELD.y + 41.0,
    pitch: 31.0,
    lit: 22.0,
    letters: Text::new(FaceId::Regular, 15.0, WHITE).left(),
};

/// Draws the window, and what stands over it.
pub(super) fn draw(canvas: &mut Canvas<'_>, window: &ProceduresWindow) {
    corner::draw(canvas, TITLE);
    procedures::options(canvas, &OPTIONS, window);
    if let Some(over) = window.over {
        procedures::over(canvas, ASKED, over);
    }
}

#[cfg(test)]
mod tests;
