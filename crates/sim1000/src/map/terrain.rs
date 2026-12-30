// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Drawing relative terrain legends, status plates, hazard annunciations, and impact areas.

use sim_glass::{Canvas, FaceId, Rect, Rgba8, Text, pt};
use sim1000_avionics::map::{Map, Room};
use sim1000_avionics::terrain::{AlertLevel, TerrainBadge, TerrainOverlayMode};

use super::Field;
use super::view::View;
use crate::colours::{AMBER, BLACK, CYAN, WHITE, YELLOW};

const DARK: Rgba8 = Rgba8::rgba(14, 18, 22, 225);
const GREY: Rgba8 = Rgba8::rgb(170, 172, 174);
const BAND_RED: Rgba8 = Rgba8::rgb(220, 32, 32);
const BAND_YELLOW: Rgba8 = Rgba8::rgb(235, 220, 20);
const BAND_GREEN: Rgba8 = Rgba8::rgb(42, 168, 42);

const LEGEND_TITLE: Text = Text::new(FaceId::Bold, 9.5, CYAN);
const LEGEND_TEXT: Text = Text::new(FaceId::Bold, 8.5, WHITE);
const PLATE_DARK: Text = Text::new(FaceId::Bold, 11.0, BLACK);
const PLATE_WHITE: Text = Text::new(FaceId::Bold, 11.0, WHITE);
const BANNER_TEXT: Text = Text::new(FaceId::Bold, 12.0, YELLOW);

/// Draws the potential impact area for an active terrain/obstacle warning or caution (`TER-035`/`TER-036`).
pub(super) fn draw_impact(canvas: &mut Canvas<'_>, view: &View, map: &Map) {
    let Some(badge) = map.terrain else {
        return;
    };
    let Some(alert) = badge.alert else {
        return;
    };
    let Some(at_ll) = alert.at else {
        return;
    };
    let Some(at) = view.of(at_ll) else {
        return;
    };
    if !view.shows(at, 20.0) {
        return;
    }
    let is_warning = alert.level == AlertLevel::Warning;
    let fill = if is_warning { BAND_RED } else { BAND_YELLOW };
    let r = if matches!(map.room, Room::Inset | Room::InsetAtRight | Room::Compass) {
        9.0
    } else {
        14.0
    };
    canvas.disc(at, r + 2.0, WHITE);
    canvas.disc(at, r, fill);
}

/// Draws terrain legends, status plates (`TER INH`/`TER TEST`), and hazard annunciations (`TER-158`).
pub(super) fn draw_status(canvas: &mut Canvas<'_>, field: &Field, map: &Map) {
    let Some(badge) = map.terrain else {
        return;
    };
    let small = matches!(map.room, Room::Inset | Room::InsetAtRight | Room::Compass);
    if map.is_terrain && !small {
        draw_legend(canvas, field.window, badge);
    } else if badge.overlay != TerrainOverlayMode::Off {
        draw_badge(canvas, field.window, badge);
    }
    if let Some(plate) = badge.status_plate() {
        let (w, h) = if small { (64.0, 16.0) } else { (78.0, 20.0) };
        let rect = Rect::new(field.window.x + 8.0, field.window.bottom() - h - 8.0, w, h);
        canvas.rounded(rect, 3.0, Some(WHITE), Some((1.0, BLACK)));
        canvas.text(
            rect.centre(),
            PLATE_DARK.sized(if small { 9.0 } else { 11.0 }),
            plate,
        );
    }
    if badge.shows_alert()
        && let Some(word) = badge.alert_label()
    {
        draw_alert_plate(canvas, field, badge, word, small);
    } else if map.is_terrain && badge.uncharted && !small {
        let rect = Rect::centred(
            pt(field.ring.0.x, field.window.bottom() - 26.0),
            178.0,
            20.0,
        );
        canvas.rounded(rect, 3.0, Some(BLACK), Some((1.0, YELLOW)));
        canvas.text(rect.centre(), BANNER_TEXT.sized(10.0), "UNCHARTED TERRAIN");
    }
}

fn draw_legend(canvas: &mut Canvas<'_>, win: Rect, badge: TerrainBadge) {
    let rect = Rect::new(win.right() - 88.0, win.y + 8.0, 80.0, 114.0);
    canvas.rounded(rect, 4.0, Some(DARK), Some((1.0, GREY)));
    canvas.text(pt(rect.x + 40.0, rect.y + 12.0), LEGEND_TITLE, "TERRAIN");
    canvas.text(pt(rect.x + 40.0, rect.y + 23.0), LEGEND_TEXT, "FT");
    let bands: [(Rgba8, &str); 4] = if badge.on_ground {
        [
            (BAND_RED, "+400"),
            (BLACK, "-100"),
            (BLACK, "-1000"),
            (BLACK, "-2000"),
        ]
    } else {
        [
            (BAND_RED, "0"),
            (BAND_RED, "-100"),
            (BAND_YELLOW, "-1000"),
            (BAND_GREEN, "-2000"),
        ]
    };
    let mut y = rect.y + 34.0;
    for (colour, label) in bands {
        canvas.fill(Rect::new(rect.x + 10.0, y, 18.0, 14.0), colour);
        canvas.frame(Rect::new(rect.x + 10.0, y, 18.0, 14.0), 1.0, GREY);
        canvas.text(pt(rect.x + 52.0, y + 7.0), LEGEND_TEXT, label);
        y += 18.0;
    }
}

fn draw_badge(canvas: &mut Canvas<'_>, win: Rect, badge: TerrainBadge) {
    let rect = Rect::new(win.right() - 56.0, win.y + 38.0, 48.0, 18.0);
    canvas.rounded(rect, 3.0, Some(DARK), Some((1.0, GREY)));
    canvas.text(rect.centre(), LEGEND_TITLE, badge.overlay.label());
}

fn draw_alert_plate(
    canvas: &mut Canvas<'_>,
    field: &Field,
    badge: TerrainBadge,
    word: &str,
    small: bool,
) {
    let is_warning = badge
        .alert
        .is_some_and(|alert| alert.level == AlertLevel::Warning);
    let (w, h) = if small { (72.0, 18.0) } else { (104.0, 24.0) };
    let rect = Rect::centred(pt(field.ring.0.x, field.window.y + h * 0.8 + 4.0), w, h);
    let bg = if is_warning { BAND_RED } else { AMBER };
    let style = if is_warning { PLATE_WHITE } else { PLATE_DARK };
    canvas.rounded(rect, 3.0, Some(bg), Some((1.5, BLACK)));
    canvas.text(
        rect.centre(),
        style.sized(if small { 9.5 } else { 12.0 }),
        word,
    );
}

#[cfg(test)]
mod tests;
