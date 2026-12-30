// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The menu with the light of the displays and of their keys in the lower right corner.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-1-20, to about half a unit. That what is highlighted looks as
//! in the other windows is assumed: the figure has nothing highlighted.

use sim_glass::{Canvas, FaceId, Text, pt};
use sim1000_avionics::backlight_menu::{BacklightMenu, Field, Line, TITLE};
use sim1000_avionics::setup::{Backlight, Lit};

use super::corner::{self, FIELD};
use super::references::{arrows, under};
use crate::colours::{BLACK, CYAN, WHITE};

/// The middle of the first name, how much higher the larger letters beside it stand, and from one line to the next.
const FIRST: f32 = FIELD.y + 36.5;
const HIGHER: f32 = 1.3;
const PITCH: f32 = 29.5;
/// The middle of the name, that of its arrows, and how far these begin beyond its letters.
const NAME: f32 = FIELD.x + 64.5;
const ARROWS: f32 = FIELD.x + 66.0;
const BEYOND: f32 = 5.5;
/// The middle of the choice, and where the intensity ends.
const CHOICE: f32 = FIELD.x + 170.5;
const INTENSITY: f32 = FIELD.x + 299.0;

const SMALL: Text = Text::new(FaceId::Regular, 11.0, CYAN);
const LARGE: Text = Text::new(FaceId::Regular, 13.6, CYAN);

/// Draws the menu.
pub(super) fn draw(canvas: &mut Canvas<'_>, menu: &BacklightMenu) {
    corner::draw(canvas, TITLE);
    let mut y = FIRST;
    for line in &menu.lines {
        one(canvas, y, line);
        y += PITCH;
    }
}

/// One line, the middle of whose name is at `y`.
fn one(canvas: &mut Canvas<'_>, y: f32, line: &Line) {
    let name = line.display.name();
    let (name, is_keys) = match line.lit {
        Lit::Screen => (format!("{name} Display"), false),
        Lit::Keys => (format!("{name} Key"), true),
    };
    let half = canvas.width(SMALL, &name) / 2.0;
    let on = |field| line.highlight == Some(field);
    word(canvas, [NAME, y], SMALL, &name, on(Field::Name));
    let feet = [ARROWS - half - BEYOND, ARROWS + half + BEYOND];
    arrows(canvas, y, feet, [is_keys, !is_keys]);
    let y = y - HIGHER;
    let choice = match line.set {
        Backlight::Automatic => "Auto",
        Backlight::Manual(_) => "Manual",
    };
    word(canvas, [CHOICE, y], LARGE, choice, on(Field::Choice));
    let figures = line.set.intensity().to_string();
    let half = canvas.width(LARGE, &figures) / 2.0;
    let style = LARGE.coloured(WHITE);
    let at = [INTENSITY - half, y];
    word(canvas, at, style, &figures, on(Field::Intensity));
}

/// A word around this place, on the ground of the highlight if that `is_here`.
fn word(canvas: &mut Canvas<'_>, [x, y]: [f32; 2], style: Text, word: &str, is_here: bool) {
    if !is_here {
        canvas.text(pt(x, y), style, word);
        return;
    }
    let half = canvas.width(style, word) / 2.0;
    under(canvas, y, [x - half, x + half]);
    canvas.text(pt(x, y), style.coloured(BLACK), word);
}

#[cfg(test)]
mod tests;
