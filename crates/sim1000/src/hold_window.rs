// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Shared drawing logic for the `Hold at` window on both PFD and MFD (`FPL-150..158`).

use avionics_base::legs::Side;
use sim_glass::{Align, Canvas, Point, Rect, Text, pt};
use sim1000_avionics::hold_window::{HoldCursor, HoldWindow};
use sim1000_avionics::setup::North;

use crate::colours::{BLACK, CYAN, LABEL, WHITE};
use crate::direct_to::button;
use crate::direction;
use crate::entry::LIT;
use crate::map::hold::{self, HoldPreview, HoldTurn};

/// Title shown at the top of the `Hold at` window.
pub(crate) const TITLE: &str = "Hold at";

/// Screen positions and text styles supplied by either PFD or MFD.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Places {
    /// Left edge and baseline of `Hold <Side> of`.
    pub(crate) header_left: Point,
    /// Right edge and baseline of the fix identifier.
    pub(crate) header_right: Point,
    /// Left edge of row labels.
    pub(crate) label_x: f32,
    /// Left edge of row values.
    pub(crate) value_x: f32,
    /// Vertical centres of the 6 fields (`Course`, `Direction`, `Leg`, `Length`, `Turn`, `EFC`).
    pub(crate) rows_y: [f32; 6],
    /// Mini-map preview box inside the window.
    pub(crate) map: Rect,
    /// Whether the map box leaves top clearance for a `"Map"` caption.
    pub(crate) has_map_label: bool,
    /// Action button (`Load?` or `Activate?`).
    pub(crate) button: Rect,
    /// Label text style.
    pub(crate) label: Text,
    /// Value text style.
    pub(crate) value: Text,
    /// Unit text style.
    pub(crate) unit: Text,
    /// Action button text style.
    pub(crate) button_text: Text,
}

/// Draws the `Hold at` window contents inside `places`.
pub(crate) fn draw(canvas: &mut Canvas<'_>, places: &Places, window: &HoldWindow, north: North) {
    let header = format!("Hold {} of", window.side);
    canvas.text(
        places.header_left,
        places.label.coloured(LABEL).left(),
        &header,
    );
    canvas.text(
        places.header_right,
        places.value.coloured(WHITE).right(),
        window.ident.as_str(),
    );
    draw_fields(canvas, places, window, north);
    draw_preview_and_button(canvas, places, window);
}

fn draw_fields(canvas: &mut Canvas<'_>, places: &Places, window: &HoldWindow, north: North) {
    let [y_crs, y_dir, y_leg, y_len, y_turn, y_efc] = places.rows_y;
    let is_at = |cursor: HoldCursor| window.cursor == cursor && !window.is_dark;
    let course = format!("{:03}\u{b0}", window.course_deg);
    let unit = direction::letter(north);
    draw_row_runs(
        canvas,
        places,
        y_crs,
        ("Course", &course, unit),
        is_at(HoldCursor::Course),
    );
    let dir = if window.is_outbound {
        "Outbound"
    } else {
        "Inbound"
    };
    draw_row_runs(
        canvas,
        places,
        y_dir,
        ("Direction", dir, ""),
        is_at(HoldCursor::Direction),
    );
    let mode = if window.is_distance {
        "Distance"
    } else {
        "Time"
    };
    draw_row_runs(
        canvas,
        places,
        y_leg,
        ("Leg", mode, ""),
        is_at(HoldCursor::LegMode),
    );
    draw_length_row(canvas, places, y_len, window, is_at(HoldCursor::Length));
    let turn = match window.turn {
        Side::Right => "Right",
        Side::Left => "Left",
    };
    let turn_label = if places.map.w >= 200.0 {
        "Turn Direction"
    } else {
        "Turn"
    };
    draw_row_runs(
        canvas,
        places,
        y_turn,
        (turn_label, turn, ""),
        is_at(HoldCursor::Turn),
    );
    let efc = window.efc_hhmm.map_or_else(
        || "__:__".to_owned(),
        |hhmm| format!("{:02}:{:02}", hhmm / 100, hhmm % 100),
    );
    draw_row_runs(
        canvas,
        places,
        y_efc,
        ("EFC Time", &efc, ""),
        is_at(HoldCursor::Efc),
    );
}

fn draw_length_row(
    canvas: &mut Canvas<'_>,
    places: &Places,
    y: f32,
    window: &HoldWindow,
    is_lit: bool,
) {
    if window.is_distance {
        let dist = format!("{:.1}", window.distance_nm);
        draw_row_runs(canvas, places, y, ("Length", &dist, "NM"), is_lit);
    } else {
        let time = format!("{}:{:02}", window.time_s / 60, window.time_s % 60);
        draw_row_runs(canvas, places, y, ("Length", &time, ""), is_lit);
    }
}

fn draw_preview_and_button(canvas: &mut Canvas<'_>, places: &Places, window: &HoldWindow) {
    let preview = HoldPreview {
        course_deg: f64::from(window.course_deg),
        is_inbound: !window.is_outbound,
        turn: match window.turn {
            Side::Right => HoldTurn::Right,
            Side::Left => HoldTurn::Left,
        },
        ident: window.ident.as_str(),
        sign: window.sign.as_ref(),
        is_active: false,
        has_top_label: places.has_map_label,
    };
    hold::draw(canvas, places.map, &preview);
    let btn_label = if window.is_activate {
        "Activate?"
    } else {
        "Load?"
    };
    let is_btn = window.cursor == HoldCursor::Button && !window.is_dark;
    button(
        canvas,
        places.button,
        places.button_text,
        (btn_label, is_btn),
    );
}

fn draw_row_runs(
    canvas: &mut Canvas<'_>,
    places: &Places,
    y: f32,
    (label, value, unit): (&str, &str, &str),
    is_lit: bool,
) {
    canvas.text(
        pt(places.label_x, y),
        places.label.coloured(LABEL).left(),
        label,
    );
    let left = places.value_x;
    let wide = canvas.width(places.value, value) + canvas.width(places.unit, unit);
    if is_lit {
        let high = LIT.min(18.0);
        canvas.fill(
            Rect::new(left - 2.0, y - high / 2.0, wide + 4.0, high),
            CYAN,
        );
    }
    let colour = if is_lit { BLACK } else { CYAN };
    let val_style = places.value.coloured(colour);
    if unit.is_empty() {
        canvas.text(pt(left, y), val_style.left(), value);
    } else {
        let unit_style = places.unit.coloured(colour);
        canvas.runs(
            pt(left, y),
            Align::Left,
            &[(val_style, value), (unit_style, unit)],
        );
    }
}

#[cfg(test)]
mod tests;
