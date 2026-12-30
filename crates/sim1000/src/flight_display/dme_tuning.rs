// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The tuning window for the automatic direction finder and distance measuring equipment, in the lower right corner.
//!
//! Places and sizes are derived from 02177-03b#fig-4-15 through #fig-4-20, fitted to the lower right corner window.

use sim_glass::{Canvas, FaceId, Rect, Rgba8, Text, pt};
use sim1000_avionics::bearings::adf::{AdfWindow, TuningField};
use sim1000_avionics::bearings::dme::DmeWindow;
use sim1000_avionics::setup::Follows;

use super::corner::{self, FIELD};
use crate::box_edge;
use crate::colours::{BLACK, CYAN, GREEN, WHITE};

const LABEL_X: f32 = FIELD.x + 12.0;
const ADF_ACTIVE_X: f32 = FIELD.x + 64.0;
const ADF_ARROW_X: f32 = FIELD.x + 140.0;
const ADF_STANDBY_X: f32 = FIELD.x + 162.0;
const ADF_ROW_Y: f32 = FIELD.y + 42.0;
const MODE_ROW_Y: f32 = FIELD.y + 70.0;
const MODE_LABEL_X: f32 = FIELD.x + 36.0;
const MODE_VALUE_X: f32 = FIELD.x + 86.0;
const VOL_LABEL_X: f32 = FIELD.x + 212.0;
const VOL_VALUE_X: f32 = FIELD.x + 248.0;
const DIVIDER_Y: f32 = FIELD.y + 88.0;
const DME_ALONE_Y: f32 = FIELD.y + 52.0;
const DME_WITH_ADF_Y: f32 = FIELD.y + 108.0;
const DME_MODE_LABEL_X: f32 = FIELD.x + 74.0;
const DME_VALUE_X: f32 = FIELD.x + 124.0;

const HIGHLIGHT_H: f32 = 22.0;
const HIGHLIGHT_PAD: f32 = 3.0;
const LIST_W: f32 = 68.0;
const LIST_H: f32 = 80.0;
const LIST_GROUND: Rgba8 = Rgba8::rgb(42, 44, 42);
const LIST_FIRST_OFFSET: f32 = 16.0;
const LIST_PITCH: f32 = 24.0;
const DIVIDER: Rgba8 = Rgba8::rgb(96, 98, 96);

const LABEL: Text = Text::new(FaceId::Regular, 13.0, WHITE).left();
const VALUE: Text = Text::new(FaceId::Regular, 15.0, WHITE);

/// Draws the tuning window.
pub(super) fn draw(canvas: &mut Canvas<'_>, window: &DmeWindow) {
    corner::draw(canvas, window.title);
    if let Some(adf) = &window.adf {
        draw_adf(canvas, adf, window.focus, window.cursor_on);
        if window.has_dme {
            canvas.fill(
                Rect::new(FIELD.x + 6.0, DIVIDER_Y, FIELD.w - 12.0, 1.0),
                DIVIDER,
            );
            draw_dme(canvas, window, DME_WITH_ADF_Y);
        }
    } else if window.has_dme {
        canvas.fill(
            Rect::new(FIELD.x + 6.0, DME_ALONE_Y + 18.0, FIELD.w - 12.0, 1.0),
            DIVIDER,
        );
        draw_dme(canvas, window, DME_ALONE_Y);
    }
}

fn draw_adf(canvas: &mut Canvas<'_>, adf: &AdfWindow, focus: TuningField, cursor_on: bool) {
    canvas.text(pt(LABEL_X, ADF_ROW_Y), LABEL, "ADF");
    let active = match adf.active_khz {
        Some(khz) => format!("{khz}.0"),
        None => String::from("____._"),
    };
    canvas.text(
        pt(ADF_ACTIVE_X, ADF_ROW_Y),
        VALUE.coloured(GREEN).left(),
        &active,
    );
    draw_exchange(canvas, ADF_ARROW_X + 8.0, ADF_ROW_Y);
    let shown_khz = adf.draft_khz.unwrap_or(adf.standby_khz);
    let standby = format!("{shown_khz:04}.0");
    let standby_focused = cursor_on && focus == TuningField::Standby;
    if let Some(pos) = adf.edit_digit.filter(|_| standby_focused) {
        draw_standby_digits(canvas, &standby, pos);
    } else {
        draw_field(canvas, ADF_STANDBY_X, ADF_ROW_Y, &standby, standby_focused);
    }

    canvas.text(pt(MODE_LABEL_X, MODE_ROW_Y), LABEL, "Mode");
    let mode_text = adf.mode.label();
    let mode_focused = cursor_on && focus == TuningField::Mode;
    draw_mode_arrows(canvas, MODE_VALUE_X, MODE_ROW_Y, mode_text);
    draw_field(
        canvas,
        MODE_VALUE_X + 10.0,
        MODE_ROW_Y,
        mode_text,
        mode_focused,
    );

    canvas.text(pt(VOL_LABEL_X, MODE_ROW_Y), LABEL, "Vol");
    let vol_text = format!("{}%", adf.volume_pct);
    let vol_focused = cursor_on && focus == TuningField::Volume;
    draw_field(canvas, VOL_VALUE_X, MODE_ROW_Y, &vol_text, vol_focused);
}

fn draw_exchange(canvas: &mut Canvas<'_>, x: f32, y: f32) {
    let half = 7.5;
    canvas.line(pt(x - half, y), pt(x + half, y), 1.6, CYAN);
    for side in [-1.0_f32, 1.0] {
        let tip = x + side * half;
        let back = tip - side * 4.0;
        let head = [pt(back, y - 4.0), pt(tip, y), pt(back, y + 4.0)];
        canvas.path(&head, 1.6, CYAN);
    }
}

fn draw_mode_arrows(canvas: &mut Canvas<'_>, x: f32, y: f32, mode_text: &str) {
    let wide = canvas.width(VALUE, mode_text);
    let left = [pt(x, y), pt(x + 5.0, y - 4.0), pt(x + 5.0, y + 4.0)];
    let right_x = x + 20.0 + wide;
    let right = [
        pt(right_x, y),
        pt(right_x - 5.0, y - 4.0),
        pt(right_x - 5.0, y + 4.0),
    ];
    canvas.polygon(&left, CYAN);
    canvas.polygon(&right, CYAN);
}

fn draw_standby_digits(canvas: &mut Canvas<'_>, text: &str, active_pos: u8) {
    let mut x = ADF_STANDBY_X;
    for (idx, ch) in text.chars().enumerate() {
        let mut buf = [0_u8; 4];
        let glyph = ch.encode_utf8(&mut buf);
        let wide = canvas.width(VALUE, glyph);
        if idx == usize::from(active_pos) {
            let ground = Rect::new(
                x - 1.0,
                ADF_ROW_Y - HIGHLIGHT_H / 2.0,
                wide + 2.0,
                HIGHLIGHT_H,
            );
            canvas.fill(ground, CYAN);
            canvas.text(pt(x, ADF_ROW_Y), VALUE.coloured(BLACK).left(), glyph);
        } else {
            canvas.text(pt(x, ADF_ROW_Y), VALUE.coloured(WHITE).left(), glyph);
        }
        x += wide;
    }
}

fn draw_dme(canvas: &mut Canvas<'_>, window: &DmeWindow, row_y: f32) {
    canvas.text(pt(LABEL_X, row_y), LABEL, "DME");
    canvas.text(pt(DME_MODE_LABEL_X, row_y), LABEL, "Mode");
    let current = window.list.unwrap_or(window.mode).label();
    let focused = window.cursor_on && window.focus == TuningField::DmeMode;
    draw_field(canvas, DME_VALUE_X, row_y, current, focused);
    if let Some(selected) = window.list {
        list(canvas, selected, row_y + 20.0);
    }
}

fn draw_field(canvas: &mut Canvas<'_>, x: f32, y: f32, text: &str, focused: bool) {
    if focused {
        let wide = canvas.width(VALUE, text);
        let ground = Rect::new(
            x - HIGHLIGHT_PAD,
            y - HIGHLIGHT_H / 2.0,
            wide + 2.0 * HIGHLIGHT_PAD,
            HIGHLIGHT_H,
        );
        canvas.fill(ground, CYAN);
        canvas.text(pt(x, y), VALUE.coloured(BLACK).left(), text);
    } else {
        canvas.text(pt(x, y), VALUE.coloured(WHITE).left(), text);
    }
}

/// Draws the drop-down list with `selected` in cyan and the others in white.
fn list(canvas: &mut Canvas<'_>, selected: Follows, top_y: f32) {
    let rect = Rect::new(DME_VALUE_X - 3.0, top_y, LIST_W, LIST_H);
    canvas.rounded(rect, 6.0, Some(LIST_GROUND), None);
    box_edge::draw(canvas, rect, 6.0, 1.0);
    for (index, item) in Follows::ALL.into_iter().enumerate() {
        let y = rect.y + LIST_FIRST_OFFSET + LIST_PITCH * index as f32;
        let colour = if item == selected { CYAN } else { WHITE };
        canvas.text(
            pt(rect.x + 8.0, y),
            VALUE.coloured(colour).left(),
            item.label(),
        );
    }
}

#[cfg(test)]
mod tests;
