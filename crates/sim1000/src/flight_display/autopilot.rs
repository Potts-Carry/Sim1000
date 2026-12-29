// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The modes of the autopilot, in the lower half of the box at the top.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-7-2, #fig-7-3, #fig-7-6 and #fig-7-14, where the box
//! has the original size, to about half a unit. What is assumed says so.

pub(super) mod bars;
pub(super) mod status_alert;

use avionics_afcs::modes::{Lateral, Vertical};
use avionics_afcs::shown::Reference;
use sim_glass::{Align, Canvas, FaceId, Point, Rect, Rgba8, Text, pt};
use sim1000_avionics::autopilot::{Active, Autopilot, Look, Modes, Sign, Waiting};

use crate::colours::{AMBER, BLACK, GREEN, RANGE_RED, WHITE};

/// The line on which every word stands.
const FOOT: f32 = 51.0;
/// The words of what is active and of what waits, and the figures of a reference with their unit.
const ACTIVE: Text = Text::new(FaceId::Regular, 17.5, GREEN);
const ARMED: Text = Text::new(FaceId::Regular, 13.0, WHITE);
const FIGURES: Text = Text::new(FaceId::Regular, 14.0, GREEN).in_cells(11.0);
const UNIT: Text = Text::new(FaceId::Regular, 10.0, GREEN);
/// Where the words begin: what waits for the bank, the active mode of the bank and that of the pitch.
const LATERAL_ARMED: f32 = 268.5;
const LATERAL: f32 = 318.0;
const VERTICAL: f32 = 501.0;
/// The middle of the word that says who flies.
const SIGN: f32 = 432.0;
/// Where the reference ends, and the two places of what waits for the pitch.
const REFERENCE: f32 = 641.0;
const VERTICAL_ARMED: [f32; 2] = [703.0, 755.0];
/// The plate behind a word: how far it goes beyond that at both sides, its upper edge and its height, and the
/// radius of its corners.
const BEYOND: f32 = 2.5;
const PLATE: [f32; 2] = [30.5, 24.0];
const ROUND: f32 = 4.0;

/// Draws the modes and the word that says who flies.
pub(super) fn modes(canvas: &mut Canvas<'_>, shown: &Autopilot) {
    let modes = &shown.modes;
    if let Some(armed) = modes.lateral_armed {
        let at = pt(LATERAL_ARMED, middle(ARMED));
        canvas.text(at, ARMED.left(), lateral(armed));
    }
    if let Some(Active { mode, look }) = modes.lateral {
        active(canvas, LATERAL, look, lateral(mode));
    }
    if let Some(Active { mode, look }) = modes.vertical {
        active(canvas, VERTICAL, look, vertical(mode));
    }
    reference(canvas, modes);
    for (right, waiting) in VERTICAL_ARMED.into_iter().zip(modes.vertical_armed) {
        if let Some(waiting) = waiting {
            let at = pt(right, middle(ARMED));
            canvas.text(at, ARMED.right(), &words(waiting));
        }
    }
    if let Some(sign) = shown.sign {
        let (word, colour) = match sign {
            Sign::Engaged => ("AP", GREEN),
            Sign::ByHand => ("CWS", WHITE),
            Sign::Disconnected { is_dark: true } => return,
            Sign::Disconnected { is_dark: false } => ("AP", AMBER),
            Sign::LetGo { is_warning: true } => ("AP", RANGE_RED),
            Sign::LetGo { is_warning: false } => ("AP", WHITE),
        };
        canvas.text(pt(SIGN, middle(ACTIVE)), ACTIVE.coloured(colour), word);
    }
}

/// The middle of letters of this size that stand on the line.
fn middle(style: Text) -> f32 {
    FOOT - style.size / 2.0
}

/// Draws the word of an active mode, which begins at `left`.
fn active(canvas: &mut Canvas<'_>, left: f32, look: Look, word: &str) {
    let (colour, plate) = match look {
        Look::Steady => (GREEN, None),
        Look::Plate => (BLACK, Some(GREEN)),
        Look::SetBack => (WHITE, None),
        Look::Lost { on_plate: true } => (BLACK, Some(AMBER)),
        Look::Lost { on_plate: false } => (AMBER, None),
    };
    if let Some(plate) = plate {
        let [top, tall] = PLATE;
        let wide = canvas.width(ACTIVE, word) + 2.0 * BEYOND;
        let place = Rect::new(left - BEYOND, top, wide, tall);
        canvas.rounded(place, ROUND, Some(plate), None);
    }
    let style = ACTIVE.coloured(colour).left();
    canvas.text(pt(left, middle(ACTIVE)), style, word);
}

/// Draws what the vertical mode keeps, with its unit. Assumed: a vertical speed of nothing has no arrow, and what
/// a mode keeps that is set back has the colour of that mode.
fn reference(canvas: &mut Canvas<'_>, modes: &Modes) {
    let (value, unit, way) = match modes.reference {
        Some(Reference::Altitude(feet)) => (feet, "FT", 0.0),
        Some(Reference::VerticalSpeed(rate)) => (rate.abs(), "FPM", rate.round()),
        Some(Reference::Airspeed(knots)) => (knots, "KT", 0.0),
        Some(Reference::Pitch(_)) | None => return,
    };
    let is_set_back = matches!(modes.vertical, Some(active) if active.look == Look::SetBack);
    let colour = if is_set_back { WHITE } else { GREEN };
    let figures = whole(value);
    let runs = [(FIGURES, figures.as_str()), (UNIT, unit)]
        .map(|(style, text)| (style.coloured(colour), text));
    let wide: f32 = runs
        .map(|(style, text)| canvas.width(style, text))
        .iter()
        .sum();
    canvas.runs(pt(REFERENCE, middle(FIGURES)), Align::Right, &runs);
    if way != 0.0 {
        let at = pt(REFERENCE - wide - 5.5, middle(FIGURES));
        let up = if way > 0.0 { -1.0 } else { 1.0 };
        arrow(canvas, at, [0.0, up], colour);
    }
}

/// The figures of a whole number. Nothing has no sign.
pub(super) fn whole(value: f64) -> String {
    format!("{:.0}", value.round() + 0.0)
}

/// Draws an arrow with its middle at `at`, as long as the figures are high, which points along `way`.
fn arrow(canvas: &mut Canvas<'_>, at: Point, [x, y]: [f32; 2], colour: Rgba8) {
    let there =
        |along: f32, aside: f32| pt(at.x + x * along - y * aside, at.y + y * along + x * aside);
    canvas.line(there(-6.5, 0.0), there(6.0, 0.0), 1.7, colour);
    let head = [there(2.5, -3.8), there(6.5, 0.0), there(2.5, 3.8)];
    canvas.path(&head, 1.7, colour);
}

/// The word of a mode of the bank. The autopilot of this aircraft follows no track and has no mode for the
/// takeoff.
const fn lateral(mode: Lateral) -> &'static str {
    match mode {
        Lateral::Roll => "ROL",
        Lateral::Heading => "HDG",
        Lateral::Track => "TRK",
        Lateral::Gps => "GPS",
        Lateral::Vor => "VOR",
        Lateral::VorApproach => "VAPP",
        Lateral::Localizer => "LOC",
        Lateral::BackCourse => "BC",
        Lateral::Level => "LVL",
        Lateral::Takeoff => "TO",
        Lateral::GoAround => "GA",
    }
}

/// The word of a mode of the pitch. It has none for the takeoff either, and none that glides.
const fn vertical(mode: Vertical) -> &'static str {
    match mode {
        Vertical::Pitch => "PIT",
        Vertical::SelectedCapture => "ALTS",
        Vertical::DescentCapture => "ALTV",
        Vertical::Altitude => "ALT",
        Vertical::VerticalSpeed => "VS",
        Vertical::Airspeed | Vertical::Glide => "FLC",
        Vertical::Descent => "VPTH",
        Vertical::Glidepath => "GP",
        Vertical::Glideslope => "GS",
        Vertical::Level => "LVL",
        Vertical::Takeoff => "TO",
        Vertical::GoAround => "GA",
    }
}

fn words(waiting: Waiting) -> String {
    match waiting {
        Waiting::One(mode) => vertical(mode).to_owned(),
        Waiting::AndDescent(mode) => format!("{}/V", vertical(mode)),
    }
}

#[cfg(test)]
mod tests;
