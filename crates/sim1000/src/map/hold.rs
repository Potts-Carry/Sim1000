// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Preview mini-map helper for the `Hold at` window: 02177-03b#s5-5-user-defined-holding-patterns (`FPL-152`).
//!
//! Draws the inbound leg solid and the outbound leg plus both semicircular turns dotted, oriented dynamically from
//! course and turn direction, with fix symbol, directional arrowheads, and compact course/turn badge.

use core::f32::consts::{FRAC_PI_2, PI};

use avionics_base::earth::wrap_360;
use sim_glass::{Canvas, FaceId, Point, Rect, Rgba8, Text, polar, pt};
use sim1000_avionics::waypoint::Sign;

use super::marks::symbol;
use crate::colours::{CYAN, MAGENTA, WHITE};

const GROUND: Rgba8 = Rgba8::rgb(10, 14, 18);
const LABEL_BG: Rgba8 = Rgba8::rgb(20, 26, 30);
const BADGE: Text = Text::new(FaceId::Bold, 9.5, CYAN);
const IDENT: Text = Text::new(FaceId::Bold, 10.0, WHITE);
const INBOUND_WIDTH: f32 = 2.5;
const DOT_RADIUS: f32 = 1.4;
const DOT_STEP: f32 = 6.5;
const ARROW_LEN: f32 = 9.0;
const ARROW_HALF_W: f32 = 4.5;
const PLATE_PAD: f32 = 3.0;
const PLATE_H: f32 = 15.0;
const BOX_INSET: f32 = 1.5;
const TOP_CLEAR: f32 = 8.0;
const PAD: f32 = 22.0;
/// Relative racetrack straight length to turn radius ratio (`L / R`).
const LEG_RATIO: f32 = 2.6;

/// Turn direction for a holding pattern preview.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "prepared for Hold at window wiring once avionics-plan exposes user-defined holds"
    )
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HoldTurn {
    /// Standard right-hand holding turns.
    Right,
    /// Non-standard left-hand holding turns.
    Left,
}

impl HoldTurn {
    const fn sign(self) -> f32 {
        match self {
            Self::Right => 1.0,
            Self::Left => -1.0,
        }
    }

    const fn letter(self) -> &'static str {
        match self {
            Self::Right => "R",
            Self::Left => "L",
        }
    }
}

/// Parameters for drawing a `Hold at` racetrack preview inside a map box.
#[derive(Debug, Clone, Copy)]
pub(crate) struct HoldPreview<'a> {
    /// Published or crew-entered course in degrees (true or magnetic per display setting).
    pub(crate) course_deg: f64,
    /// `true` when `course_deg` is inbound to the fix, `false` when outbound from it.
    pub(crate) is_inbound: bool,
    /// Turn direction of the racetrack.
    pub(crate) turn: HoldTurn,
    /// Fix identifier label (empty string suppresses the plate).
    pub(crate) ident: &'a str,
    /// Optional waypoint symbol drawn at the holding fix.
    pub(crate) sign: Option<&'a Sign>,
    /// Draws in magenta when active, white while being configured or ahead.
    pub(crate) is_active: bool,
    /// Leaves clearance at the top edge for a `"Map"` box title.
    pub(crate) has_top_label: bool,
}

/// Screen-space geometry of one fitted holding racetrack.
#[derive(Debug, Clone, Copy)]
struct Geometry {
    fix: Point,
    inbound_start: Point,
    outbound_start: Point,
    outbound_end: Point,
    fix_turn_centre: Point,
    out_turn_centre: Point,
    radius: f32,
    inbound_angle: f32,
    outbound_angle: f32,
    turn_sign: f32,
}

/// Draws the `Hold at` racetrack preview inside `rect` (`FPL-152`).
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "prepared for Hold at window wiring once avionics-plan exposes user-defined holds"
    )
)]
pub(crate) fn draw(canvas: &mut Canvas<'_>, rect: Rect, preview: &HoldPreview<'_>) {
    let top = if preview.has_top_label {
        TOP_CLEAR
    } else {
        BOX_INSET
    };
    let field = Rect::new(
        rect.x + BOX_INSET,
        rect.y + top,
        (rect.w - 2.0 * BOX_INSET).max(0.0),
        (rect.h - top - BOX_INSET).max(0.0),
    );
    let colour = if preview.is_active { MAGENTA } else { WHITE };
    canvas.clipped(field, |canvas| {
        canvas.fill(field, GROUND);
        if field.w < 24.0 || field.h < 24.0 {
            return;
        }
        let geom = fit_geometry(field, preview);
        draw_dotted_outbound(&geom, canvas, colour);
        canvas.line(geom.inbound_start, geom.fix, INBOUND_WIDTH, colour);
        draw_arrowhead(
            canvas,
            midpoint(geom.inbound_start, geom.fix),
            geom.inbound_angle,
            colour,
        );
        draw_arrowhead(
            canvas,
            midpoint(geom.outbound_start, geom.outbound_end),
            geom.outbound_angle,
            colour,
        );
        draw_fix(canvas, geom.fix, preview.sign, preview.ident);
        draw_badge(canvas, field, preview);
    });
}

fn fit_geometry(field: Rect, preview: &HoldPreview<'_>) -> Geometry {
    let inbound_deg = if preview.is_inbound {
        wrap_360(preview.course_deg)
    } else {
        wrap_360(preview.course_deg + 180.0)
    };
    let in_rad = (inbound_deg as f32).to_radians();
    // Screen coordinates: 0° = north = (0, -1), 90° = east = (+1, 0).
    let (in_x, in_y) = (in_rad.sin(), -in_rad.cos());
    let turn_sign = preview.turn.sign();
    // Turning right (+1) from inbound rotates +90° clockwise: (x, y) -> (-y, x).
    let (side_x, side_y) = (-in_y * turn_sign, in_x * turn_sign);
    let half_leg = LEG_RATIO * 0.5;
    let max_x = (half_leg * in_x).abs() + side_x.abs() + 1.0;
    let max_y = (half_leg * in_y).abs() + side_y.abs() + 1.0;
    let avail_w = (field.w * 0.5 - PAD).max(8.0);
    let avail_h = (field.h * 0.5 - PAD).max(8.0);
    let radius = (avail_w / max_x).min(avail_h / max_y).max(6.0);
    let leg = radius * LEG_RATIO;
    let centre = field.centre();
    let offset = |along: f32, across: f32| {
        pt(
            centre.x + along * in_x + across * side_x,
            centre.y + along * in_y + across * side_y,
        )
    };
    let inbound_angle = in_y.atan2(in_x);
    let outbound_angle = (-in_y).atan2(-in_x);
    Geometry {
        fix: offset(leg * 0.5, -radius),
        inbound_start: offset(-leg * 0.5, -radius),
        outbound_start: offset(leg * 0.5, radius),
        outbound_end: offset(-leg * 0.5, radius),
        fix_turn_centre: offset(leg * 0.5, 0.0),
        out_turn_centre: offset(-leg * 0.5, 0.0),
        radius,
        inbound_angle,
        outbound_angle,
        turn_sign,
    }
}

fn draw_dotted_outbound(geom: &Geometry, canvas: &mut Canvas<'_>, colour: Rgba8) {
    let start_fix_arc = geom.inbound_angle - geom.turn_sign * FRAC_PI_2;
    draw_dotted_arc(
        canvas,
        geom.fix_turn_centre,
        geom.radius,
        start_fix_arc,
        geom.turn_sign * PI,
        colour,
    );
    draw_dotted_line(canvas, geom.outbound_start, geom.outbound_end, colour);
    let start_out_arc = geom.outbound_angle - geom.turn_sign * FRAC_PI_2;
    draw_dotted_arc(
        canvas,
        geom.out_turn_centre,
        geom.radius,
        start_out_arc,
        geom.turn_sign * PI,
        colour,
    );
}

fn draw_dotted_arc(
    canvas: &mut Canvas<'_>,
    centre: Point,
    radius: f32,
    from_rad: f32,
    sweep_rad: f32,
    colour: Rgba8,
) {
    let arc_len = radius * sweep_rad.abs();
    let count = (arc_len / DOT_STEP).round().max(3.0) as u32;
    for step in 0..=count {
        let angle = from_rad + sweep_rad * (step as f32 / count as f32);
        canvas.disc(polar(centre, radius, angle), DOT_RADIUS, colour);
    }
}

fn draw_dotted_line(canvas: &mut Canvas<'_>, from: Point, to: Point, colour: Rgba8) {
    let len = (to.x - from.x).hypot(to.y - from.y);
    let count = (len / DOT_STEP).round().max(2.0) as u32;
    for step in 0..=count {
        let part = step as f32 / count as f32;
        let at = pt(
            from.x + (to.x - from.x) * part,
            from.y + (to.y - from.y) * part,
        );
        canvas.disc(at, DOT_RADIUS, colour);
    }
}

fn draw_arrowhead(canvas: &mut Canvas<'_>, at: Point, angle: f32, colour: Rgba8) {
    let foot = polar(at, -ARROW_LEN * 0.5, angle);
    let side = angle + FRAC_PI_2;
    let corners = [
        polar(at, ARROW_LEN * 0.5, angle),
        polar(foot, ARROW_HALF_W, side),
        polar(foot, -ARROW_HALF_W, side),
    ];
    canvas.polygon(&corners, colour);
}

fn draw_fix(canvas: &mut Canvas<'_>, at: Point, sign: Option<&Sign>, ident: &str) {
    canvas.disc(at, 9.0, LABEL_BG);
    canvas.ring(at, 9.0, 1.2, WHITE);
    match sign {
        Some(sign) => symbol(canvas, at, sign),
        None => canvas.disc(at, 3.0, WHITE),
    }
    if !ident.is_empty() {
        let wide = canvas.width(IDENT, ident) + 2.0 * PLATE_PAD;
        let plate = Rect::centred(pt(at.x, at.y - 17.0), wide, PLATE_H);
        canvas.fill(plate, LABEL_BG);
        canvas.frame(plate, 1.0, WHITE);
        canvas.text(plate.centre(), IDENT, ident);
    }
}

fn draw_badge(canvas: &mut Canvas<'_>, field: Rect, preview: &HoldPreview<'_>) {
    let mode = if preview.is_inbound { "IN" } else { "OUT" };
    let course = wrap_360(preview.course_deg).round() as u16 % 360;
    let label = format!("{course:03}\u{b0} {mode} {}", preview.turn.letter());
    let wide = canvas.width(BADGE, &label) + 2.0 * PLATE_PAD;
    let box_rect = Rect::new(field.x + 4.0, field.y + 4.0, wide, 15.0);
    canvas.rounded(box_rect, 3.0, Some(LABEL_BG), Some((1.0, WHITE)));
    canvas.text(box_rect.centre(), BADGE, &label);
}

fn midpoint(a: Point, b: Point) -> Point {
    pt(f32::midpoint(a.x, b.x), f32::midpoint(a.y, b.y))
}
