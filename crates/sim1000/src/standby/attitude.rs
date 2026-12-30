// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Attitude sphere, pitch ladder, roll scale, slip trapezoid, standard-rate wing pointers,
//! and fixed aircraft symbol (`SYS-380`, `SYS-381`, `SYS-382`, `SYS-395`).

use sim_glass::{Canvas, FaceId, LayerId, Point, Rect, Text, polar, pt};
use sim1000_avionics::flight_display::standby::StandbyShown;

use super::CENTRE;
use crate::colours::{BLACK, GROUND, LOST, SHADED, SKY, SKY_LOW, WHITE, YELLOW};

/// Pixels per degree of pitch on the circular dial.
const PX_PER_DEG: f32 = 4.6;
/// Radius of the roll scale arc.
const ROLL_R: f32 = 176.0;
/// Pitch mark half-widths (10 deg, 5 deg, 2.5 deg).
const W_TEN: f32 = 42.0;
const W_FIVE: f32 = 22.0;
const W_SHORT: f32 = 12.0;
/// Pitch label style.
const PITCH_TXT: Text = Text::new(FaceId::Regular, 12.0, WHITE);

pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &StandbyShown) {
    let pitch = shown.attitude.pitch.valid().map(|v| v.0 as f32);
    let bank = shown.attitude.bank.valid().map(|v| v.0 as f32);
    let (Some(pitch), Some(bank)) = (pitch, bank) else {
        draw_lost(canvas);
        return;
    };
    let turned = -bank.to_radians();
    canvas.placed(CENTRE, turned, |canvas| {
        canvas.layer(LayerId::Background);
        let horizon = pitch * PX_PER_DEG;
        canvas.fill(Rect::new(-400.0, -400.0, 800.0, 400.0 + horizon), SKY);
        canvas.shade(Rect::new(-400.0, horizon - 46.0, 800.0, 46.0), SKY, SKY_LOW);
        canvas.fill(Rect::new(-400.0, horizon, 800.0, 400.0 - horizon), GROUND);
        canvas.line(pt(-400.0, horizon), pt(400.0, horizon), 2.0, WHITE);
        canvas.layer(LayerId::Attitude);
        draw_pitch_marks(canvas, pitch);
    });
    canvas.layer(LayerId::Attitude);
    canvas.placed(CENTRE, turned, |canvas| {
        draw_roll_scale(canvas, shown.std_rate_bank_deg.map(|d| d as f32));
    });
    draw_roll_pointer_and_slip(canvas, shown);
    draw_aircraft_symbol(canvas);
}

fn draw_lost(canvas: &mut Canvas<'_>) {
    canvas.layer(LayerId::Background);
    canvas.fill(Rect::new(0.0, 0.0, 480.0, 480.0), BLACK);
    canvas.layer(LayerId::Annunciation);
    let field = Rect::new(110.0, 120.0, 260.0, 200.0);
    LOST.field(canvas, field);
    LOST.cross(canvas, field);
}

fn draw_pitch_marks(canvas: &mut Canvas<'_>, pitch: f32) {
    // Every 2.5 deg inside +/-20 deg, every 5 deg beyond (+/-25..=60).
    let mut tenths = -600_i32;
    while tenths <= 600 {
        let deg = tenths as f32 / 10.0;
        let step = if deg.abs() < 20.0 { 25 } else { 50 };
        let y = (pitch - deg) * PX_PER_DEG;
        if deg != 0.0 && y.abs() < 118.0 {
            let half = if tenths % 100 == 0 {
                W_TEN
            } else if tenths % 50 == 0 {
                W_FIVE
            } else {
                W_SHORT
            };
            canvas.line(pt(-half, y), pt(half, y), 1.6, WHITE);
            if tenths % 100 == 0 {
                let label = format!("{}", (tenths / 10).abs());
                canvas.rimmed_text(pt(-half - 6.0, y), PITCH_TXT.right(), (1.2, BLACK), &label);
                canvas.rimmed_text(pt(half + 6.0, y), PITCH_TXT.left(), (1.2, BLACK), &label);
            }
        }
        tenths = tenths.saturating_add(step);
    }
}

fn draw_roll_scale(canvas: &mut Canvas<'_>, std_rate_deg: Option<f32>) {
    // Arc from -60 to +60 degrees clockwise from straight up (radians).
    canvas.arc(
        pt(0.0, 0.0),
        ROLL_R,
        [(-60.0_f32).to_radians(), (120.0_f32).to_radians()],
        1.8,
        WHITE,
    );
    // Inverted white triangle at zero.
    let zero = [
        pt(0.0, -ROLL_R),
        pt(-8.0, -ROLL_R - 14.0),
        pt(8.0, -ROLL_R - 14.0),
    ];
    canvas.polygon(&zero, WHITE);
    // Minor ticks at 10/20, major at 30/60, hollow triangles at 45.
    for deg in [-60_i32, -30, -20, -10, 10, 20, 30, 60] {
        let len = if deg.abs() == 30 || deg.abs() == 60 {
            16.0
        } else {
            9.0
        };
        let rad = (deg as f32 - 90.0).to_radians();
        let inner = pt(ROLL_R * rad.cos(), ROLL_R * rad.sin());
        let outer = pt((ROLL_R + len) * rad.cos(), (ROLL_R + len) * rad.sin());
        canvas.line(inner, outer, if len > 10.0 { 2.0 } else { 1.4 }, WHITE);
    }
    for deg in [-45.0_f32, 45.0] {
        canvas.placed(pt(0.0, 0.0), deg.to_radians(), |canvas| {
            let tri = [
                pt(0.0, -ROLL_R - 2.0),
                pt(-6.0, -ROLL_R - 12.0),
                pt(6.0, -ROLL_R - 12.0),
            ];
            canvas.outline(&tri, 1.4, WHITE);
        });
    }
    // Standard-rate turn airplane symbols left and right at TAS-derived bank angle (SYS-382).
    if let Some(bank) = std_rate_deg {
        for side in [-bank, bank] {
            let at = polar(pt(0.0, 0.0), ROLL_R - 1.0, (side - 90.0).to_radians());
            draw_turn_airplane(canvas, at, side.to_radians());
        }
    }
}

fn draw_turn_airplane(canvas: &mut Canvas<'_>, at: Point, angle_rad: f32) {
    canvas.placed(at, angle_rad, |canvas| {
        canvas.line(pt(-7.0, 0.0), pt(7.0, 0.0), 1.6, WHITE);
        canvas.line(pt(0.0, -5.0), pt(0.0, 4.0), 1.6, WHITE);
        canvas.line(pt(-3.0, 4.0), pt(3.0, 4.0), 1.4, WHITE);
    });
}

fn draw_roll_pointer_and_slip(canvas: &mut Canvas<'_>, shown: &StandbyShown) {
    let tip = pt(CENTRE.x, CENTRE.y - ROLL_R + 2.0);
    let tri = [
        tip,
        pt(tip.x - 8.0, tip.y + 13.0),
        pt(tip.x + 8.0, tip.y + 13.0),
    ];
    canvas.polygon(&tri, WHITE);
    if let Some(slip) = shown.attitude.side_force.valid() {
        let shift = (slip.0 as f32 * 80.0).clamp(-36.0, 36.0);
        let y = tip.y + 16.0;
        let trap = [
            pt(tip.x + shift - 8.0, y),
            pt(tip.x + shift + 8.0, y),
            pt(tip.x + shift + 11.0, y + 6.0),
            pt(tip.x + shift - 11.0, y + 6.0),
        ];
        canvas.edged_polygon(&trap, WHITE, 1.0, BLACK);
    }
}

fn draw_aircraft_symbol(canvas: &mut Canvas<'_>) {
    let (cx, cy) = (CENTRE.x, CENTRE.y);
    let left_top = [
        pt(cx - 82.0, cy),
        pt(cx - 32.0, cy),
        pt(cx - 32.0, cy + 5.0),
        pt(cx - 82.0, cy + 5.0),
    ];
    let right_top = [
        pt(cx + 32.0, cy),
        pt(cx + 82.0, cy),
        pt(cx + 82.0, cy + 5.0),
        pt(cx + 32.0, cy + 5.0),
    ];
    let wing_left = [
        pt(cx, cy),
        pt(cx - 34.0, cy + 14.0),
        pt(cx - 18.0, cy + 14.0),
    ];
    let wing_right = [
        pt(cx, cy),
        pt(cx + 34.0, cy + 14.0),
        pt(cx + 18.0, cy + 14.0),
    ];
    canvas.edged_polygon(&left_top, YELLOW, 1.0, BLACK);
    canvas.edged_polygon(&right_top, YELLOW, 1.0, BLACK);
    canvas.edged_polygon(&wing_left, YELLOW, 1.0, BLACK);
    canvas.edged_polygon(&wing_right, SHADED, 1.0, BLACK);
}
