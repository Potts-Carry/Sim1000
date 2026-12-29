// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window with the procedures over the right of the page.
//!
//! Its places and sizes are derived: measured in 02177-03b#fig-5-74, made larger until the window has the width
//! of the one in which a waypoint is entered. That one is higher than this would be then, so the lines at the foot
//! have their distance from the lower edge.

use avionics_base::navdata::ProcedureKind;
use sim_glass::{Canvas, FaceId, LayerId, Rect, Text, pt};
use sim1000_avionics::procedures::{KINDS, ProceduresWindow, TITLE};

use super::named_box::{self, Look};
use super::waypoint_window::{self, ASKED, BOX, WINDOW};
use crate::colours::{LABEL, WHITE};
use crate::procedure_name;
use crate::procedures::{self, Options};

const SMALL: Text = Text::new(FaceId::Regular, 12.0, WHITE);
const VALUE: Text = Text::new(FaceId::Regular, 14.0, WHITE).left();
const LEFT: f32 = WINDOW.x + 20.5;
const NAME: f32 = WINDOW.x + 34.0;
const BOXES: [(&str, Rect); 2] = [
    ("Options", boxed(39.5, 165.0)),
    ("Loaded", boxed(226.0, 164.5)),
];
const OPTIONS: Options = Options {
    left: LEFT,
    first: WINDOW.y + 59.5,
    pitch: 25.7,
    lit: 20.0,
    letters: VALUE,
};
/// The middle of the first kind of procedure, from there to its name, and from one kind to the next.
const LOADED: [f32; 3] = [WINDOW.y + 247.0, 25.0, 51.0];
const ROOM: f32 = 246.0;
/// The two lines at the foot, by their distance from the lower edge.
const FOOT: [(f32, &str); 2] = [
    (50.0, "Press the \"PROC\" key to"),
    (31.5, "view the previous page"),
];
/// What stands in the place of a name that there is not.
const NOTHING: &str = "____-";

/// A box so far below the upper edge of the window and so high.
const fn boxed(top: f32, high: f32) -> Rect {
    Rect::new(WINDOW.x + 14.5, WINDOW.y + top, 262.0, high)
}

const fn name(kind: ProcedureKind) -> &'static str {
    match kind {
        ProcedureKind::Approach => "Approach:",
        ProcedureKind::Arrival => "Arrival:",
        ProcedureKind::Departure => "Departure:",
    }
}

/// Its field.
pub(super) fn field(window: &ProceduresWindow) -> Rect {
    match window.over {
        // What is asked reaches beyond the window to the left.
        Some(_) => Rect::new(ASKED.x, WINDOW.y, WINDOW.x + WINDOW.w - ASKED.x, WINDOW.h),
        None => WINDOW,
    }
}

/// Draws the window over the page, and what stands over it.
pub(super) fn draw(canvas: &mut Canvas<'_>, window: &ProceduresWindow) {
    canvas.layer(LayerId::Annunciation);
    waypoint_window::ground(canvas, WINDOW);
    let middle = WINDOW.x + 146.5;
    canvas.text(pt(middle, WINDOW.y + 18.7), SMALL, TITLE);
    let look = Look {
        name: SMALL.left(),
        ..BOX
    };
    for (name, whole) in BOXES {
        named_box::draw_in(canvas, &look, name, NAME, whole);
    }
    procedures::options(canvas, &OPTIONS, window);
    let [mut y, below, pitch] = LOADED;
    for (kind, loaded) in KINDS.into_iter().zip(&window.loaded) {
        canvas.text(pt(LEFT, y), SMALL.coloured(LABEL).left(), name(kind));
        let at = pt(LEFT, y + below);
        match loaded {
            Some(loaded) => {
                let letters = (VALUE, VALUE.sized(10.0));
                procedure_name::whole(loaded).draw(canvas, at, letters, ROOM);
            }
            None => canvas.text(at, VALUE, NOTHING),
        }
        y += pitch;
    }
    for (above, words) in FOOT {
        canvas.text(
            pt(middle, WINDOW.y + WINDOW.h - above),
            SMALL.sized(13.0),
            words,
        );
    }
    if let Some(over) = window.over {
        procedures::over(canvas, ASKED, over);
    }
}

#[cfg(test)]
mod tests;
