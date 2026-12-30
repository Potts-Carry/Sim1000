// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Drawing traffic advisories, proximate/other/ground targets, motion vectors, and status badges.

use sim_glass::{Canvas, FaceId, Point, Rect, Rgba8, Text, polar, pt};
use sim1000_avionics::map::{Map, Room};
use sim1000_avionics::traffic::{
    ReceiverState, Threat, TrafficBadge, TrafficMode, TrafficTrack, TrafficView, VectorMode,
    altitude_label,
};

use super::Field;
use super::view::View;
use crate::colours::{AMBER, BLACK, CYAN, WHITE, YELLOW};

const BROWN: Rgba8 = Rgba8::rgb(166, 108, 42);
const DARK: Rgba8 = Rgba8::rgba(14, 18, 22, 220);
const GREY: Rgba8 = Rgba8::rgb(170, 172, 174);
const ALERT_RED: Rgba8 = Rgba8::rgb(220, 40, 40);
const VECTOR_CYAN: Rgba8 = Rgba8::rgb(0, 220, 220);

const STATUS_TITLE: Text = Text::new(FaceId::Bold, 10.0, CYAN);
const STATUS_OK: Text = Text::new(FaceId::Bold, 10.5, WHITE);
const STATUS_WARN: Text = Text::new(FaceId::Bold, 10.5, AMBER);
const STATUS_FAIL: Text = Text::new(FaceId::Bold, 10.5, ALERT_RED);
const BANNER_TEXT: Text = Text::new(FaceId::Bold, 12.0, BLACK);
const BADGE_TEXT: Text = Text::new(FaceId::Bold, 9.0, CYAN);
const ALT_WHITE: Text = Text::new(FaceId::Bold, 10.0, WHITE);
const ALT_YELLOW: Text = Text::new(FaceId::Bold, 10.0, YELLOW);
const ALT_BROWN: Text = Text::new(FaceId::Bold, 9.5, BROWN);

/// Draws the inner clock ring and tick marks on the dedicated traffic display.
pub(super) fn draw_rings(canvas: &mut Canvas<'_>, field: &Field) {
    let (middle, outer) = field.ring;
    let inner = outer * 0.5;
    canvas.ring(middle, inner, 1.0, GREY);
    for hour in 0_u8..12 {
        let angle = (f32::from(hour) * 30.0).to_radians();
        let a = polar(middle, inner - 3.5, angle);
        let b = polar(middle, inner + 3.5, angle);
        canvas.path(&[a, b], 1.0, GREY);
        let oa = polar(middle, outer - 5.0, angle);
        let ob = polar(middle, outer, angle);
        canvas.path(&[oa, ob], 1.5, WHITE);
    }
}

/// Draws every visible traffic track on the map.
pub(super) fn draw_tracks(
    canvas: &mut Canvas<'_>,
    field: &Field,
    view: &View,
    map: &Map,
    traffic: &TrafficView,
) {
    let Some(badge) = map.traffic else {
        return;
    };
    let scale = if matches!(map.room, Room::Inset | Room::InsetAtRight | Room::Compass) {
        0.72
    } else {
        1.0
    };
    let (ring_centre, ring_radius) = field.ring;
    // Draw lowest threat first so traffic advisories sit clearly on top.
    for track in traffic.tracks.items().iter().rev() {
        if !map.is_traffic && !badge.filter.allows(track.threat) {
            continue;
        }
        if track.threat == Threat::Ground && !badge.is_own_ground {
            continue;
        }
        let Some(raw) = view.of(track.traffic.at) else {
            continue;
        };
        let dx = raw.x - ring_centre.x;
        let dy = raw.y - ring_centre.y;
        let dist_px = dx.hypot(dy);
        let out_of_range = dist_px > ring_radius;
        if out_of_range && track.threat != Threat::Alert {
            continue;
        }
        let at = if out_of_range {
            let ratio = ring_radius / dist_px;
            pt(ring_centre.x + dx * ratio, ring_centre.y + dy * ratio)
        } else {
            raw
        };
        if !out_of_range && !view.shows(at, 18.0) {
            continue;
        }
        if !out_of_range {
            draw_vector(canvas, at, view, map, field.ring.1, track, badge.vectors);
        }
        draw_symbol(canvas, at, view, track, out_of_range, scale);
        draw_altitude_and_trend(canvas, at, track, scale);
    }
}

/// Draws status boxes and alert banners for the dedicated traffic page or map overlay badge.
pub(super) fn draw_status(canvas: &mut Canvas<'_>, field: &Field, map: &Map, track_count: usize) {
    let Some(badge) = map.traffic else {
        return;
    };
    let win = field.window;
    if !map.is_traffic {
        draw_overlay_badge(canvas, win, badge);
        if badge.shows_alert() {
            draw_alert_banner(canvas, field, 0.78);
        }
        return;
    }
    let small = matches!(map.room, Room::Inset | Room::InsetAtRight | Room::Compass);
    if !small {
        let box_rect = Rect::new(win.right() - 136.0, win.y + 8.0, 128.0, 72.0);
        canvas.rounded(box_rect, 4.0, Some(DARK), Some((1.0, GREY)));
        let status_style = match badge.receiver {
            ReceiverState::Failed => STATUS_FAIL,
            ReceiverState::Unavailable | ReceiverState::Standby => STATUS_WARN,
            ReceiverState::Operating => STATUS_OK,
        };
        canvas.text(
            pt(box_rect.x + 64.0, box_rect.y + 13.0),
            STATUS_TITLE,
            badge.service_label(),
        );
        canvas.text(
            pt(box_rect.x + 64.0, box_rect.y + 29.0),
            status_style,
            badge.status_label(),
        );
        let mode_line = format!(
            "{}  {}",
            altitude_label(badge.altitude),
            badge.vectors.label()
        );
        canvas.text(
            pt(box_rect.x + 64.0, box_rect.y + 45.0),
            BADGE_TEXT,
            &mode_line,
        );
        let count_line = format!("TRK {track_count:02}  {}", badge.filter.label());
        canvas.text(
            pt(box_rect.x + 64.0, box_rect.y + 60.0),
            BADGE_TEXT.coloured(WHITE),
            &count_line,
        );
        draw_page_notice(canvas, field, badge, track_count);
    } else {
        draw_overlay_badge(canvas, win, badge);
    }
    if badge.shows_alert() {
        draw_alert_banner(canvas, field, if small { 0.78 } else { 1.0 });
    }
}

fn draw_page_notice(canvas: &mut Canvas<'_>, field: &Field, badge: TrafficBadge, tracks: usize) {
    let notice = match (badge.mode, badge.receiver) {
        (TrafficMode::Standby, _) => Some(("TRAFFIC STANDBY", AMBER)),
        (TrafficMode::Test, _) => Some(("TRAFFIC TEST", CYAN)),
        (_, ReceiverState::Failed) => Some(("TRAFFIC FAIL", ALERT_RED)),
        (_, ReceiverState::Standby) => Some(("TRAFFIC STANDBY", AMBER)),
        (_, ReceiverState::Unavailable) => Some(("NO TRAFFIC DATA", AMBER)),
        (_, ReceiverState::Operating) if tracks == 0 => Some(("NO TRAFFIC", GREY)),
        _ => None,
    };
    let Some((label, colour)) = notice else {
        return;
    };
    let rect = Rect::centred(
        pt(field.ring.0.x, field.window.bottom() - 28.0),
        146.0,
        22.0,
    );
    canvas.rounded(rect, 3.0, Some(DARK), Some((1.0, colour)));
    canvas.text(rect.centre(), STATUS_OK.coloured(colour), label);
}

fn draw_overlay_badge(canvas: &mut Canvas<'_>, win: Rect, badge: TrafficBadge) {
    let rect = Rect::new(win.right() - 68.0, win.y + 4.0, 62.0, 30.0);
    canvas.rounded(rect, 3.0, Some(DARK), Some((1.0, GREY)));
    let cx = rect.x + 31.0;
    // Small diamond traffic icon above the altitude band label (TFC-132).
    let icon = [
        pt(cx, rect.y + 4.0),
        pt(cx + 5.0, rect.y + 9.0),
        pt(cx, rect.y + 14.0),
        pt(cx - 5.0, rect.y + 9.0),
    ];
    let fill = if badge.shows_alert() { YELLOW } else { WHITE };
    canvas.polygon(&icon, fill);
    canvas.text(
        pt(cx, rect.y + 23.0),
        BADGE_TEXT,
        altitude_label(badge.altitude),
    );
}

fn draw_alert_banner(canvas: &mut Canvas<'_>, field: &Field, scale: f32) {
    let (w, h) = (90.0 * scale, 22.0 * scale);
    let rect = Rect::centred(
        pt(field.ring.0.x, field.ring.0.y - field.ring.1 - h * 0.7),
        w,
        h,
    );
    let clamped = Rect::new(
        rect.x.max(field.window.x + 4.0),
        rect.y.max(field.window.y + 4.0),
        rect.w,
        rect.h,
    );
    canvas.rounded(clamped, 3.0, Some(YELLOW), Some((1.5, BLACK)));
    canvas.text(
        clamped.centre(),
        BANNER_TEXT.sized(BANNER_TEXT.size * scale),
        "TRAFFIC",
    );
}

fn draw_vector(
    canvas: &mut Canvas<'_>,
    at: Point,
    view: &View,
    map: &Map,
    ring_radius: f32,
    track: &TrafficTrack,
    vectors: VectorMode,
) {
    let (north_kt, east_kt) = match vectors {
        VectorMode::Off => return,
        VectorMode::Relative => match track.relative_kt {
            Some([n, e]) => (n, e),
            None => return,
        },
        VectorMode::Absolute => match track.traffic.track_deg {
            Some(deg) => {
                let rad = deg.to_radians();
                (
                    track.traffic.ground_speed_kt * rad.cos(),
                    track.traffic.ground_speed_kt * rad.sin(),
                )
            }
            None => return,
        },
    };
    let speed = north_kt.hypot(east_kt);
    if speed < 1.0 {
        return;
    }
    let dist_nm = speed / 60.0;
    let px = if map.range.metres() > 0.0 {
        let ratio = dist_nm / (map.range.metres() / 1_852.0);
        (ratio as f32 * ring_radius).clamp(8.0, ring_radius * 0.45)
    } else {
        16.0
    };
    let (sin, cos) = view.turned(0.0).sin_cos();
    let dx = (east_kt as f32) * cos + (north_kt as f32) * sin;
    let dy = (east_kt as f32) * sin - (north_kt as f32) * cos;
    let len = dx.hypot(dy);
    if len <= f32::EPSILON {
        return;
    }
    let end = pt(at.x + dx / len * px, at.y + dy / len * px);
    canvas.path(&[at, end], 1.3, VECTOR_CYAN);
}

fn draw_symbol(
    canvas: &mut Canvas<'_>,
    at: Point,
    view: &View,
    track: &TrafficTrack,
    out_of_range: bool,
    scale: f32,
) {
    let r = 8.0 * scale;
    let dir = track.traffic.track_deg.map(|deg| view.turned(deg));
    match track.threat {
        Threat::Alert => {
            if out_of_range {
                let inward = view.turned(track.bearing_deg + 180.0);
                draw_half_disc(canvas, at, r, inward);
            } else {
                canvas.disc(at, r, BLACK);
                canvas.disc(at, r - 1.2 * scale, YELLOW);
            }
            if let Some(angle) = dir {
                draw_arrowhead(canvas, at, angle, 6.5 * scale, YELLOW, BLACK);
            }
        }
        Threat::Near => match dir {
            Some(angle) => draw_arrowhead(canvas, at, angle, 7.5 * scale, WHITE, BLACK),
            None => draw_diamond(canvas, at, r * 0.85, WHITE, BLACK, true),
        },
        Threat::Other => match dir {
            Some(angle) => draw_open_arrowhead(canvas, at, angle, 7.5 * scale, WHITE),
            None => draw_diamond(canvas, at, r * 0.85, WHITE, BLACK, false),
        },
        Threat::Ground if track.traffic.vehicle => draw_vehicle(canvas, at, r * 0.8),
        Threat::Ground => match dir {
            Some(angle) => draw_arrowhead(canvas, at, angle, 7.0 * scale, BLACK, BROWN),
            None => draw_diamond(canvas, at, r * 0.85, BLACK, BROWN, true),
        },
    }
}

fn draw_half_disc(canvas: &mut Canvas<'_>, at: Point, r: f32, inward: f32) {
    canvas.disc(at, r, BLACK);
    let mut inner_half = Vec::with_capacity(13);
    for step in 0_u8..=12 {
        let angle = inward - core::f32::consts::FRAC_PI_2
            + (f32::from(step) / 12.0) * core::f32::consts::PI;
        inner_half.push(polar(at, r - 1.0, angle));
    }
    canvas.polygon(&inner_half, YELLOW);
    canvas.ring(at, r, 1.2, YELLOW);
}

fn draw_arrowhead(
    canvas: &mut Canvas<'_>,
    at: Point,
    angle: f32,
    size: f32,
    fill: Rgba8,
    edge: Rgba8,
) {
    let tip = polar(at, size, angle);
    let left = polar(at, size * 0.85, angle + 2.35);
    let notch = polar(at, size * 0.3, angle + core::f32::consts::PI);
    let right = polar(at, size * 0.85, angle - 2.35);
    let corners = [tip, left, notch, right];
    canvas.polygon(&corners, fill);
    canvas.outline(&corners, 1.2, edge);
}

fn draw_open_arrowhead(canvas: &mut Canvas<'_>, at: Point, angle: f32, size: f32, colour: Rgba8) {
    let tip = polar(at, size, angle);
    let left = polar(at, size * 0.85, angle + 2.35);
    let notch = polar(at, size * 0.3, angle + core::f32::consts::PI);
    let right = polar(at, size * 0.85, angle - 2.35);
    let corners = [tip, left, notch, right];
    canvas.polygon(&corners, BLACK);
    canvas.outline(&corners, 1.6, colour);
}

fn draw_diamond(
    canvas: &mut Canvas<'_>,
    at: Point,
    size: f32,
    fill: Rgba8,
    edge: Rgba8,
    solid: bool,
) {
    let corners = [
        pt(at.x, at.y - size),
        pt(at.x + size, at.y),
        pt(at.x, at.y + size),
        pt(at.x - size, at.y),
    ];
    canvas.polygon(&corners, if solid { fill } else { BLACK });
    canvas.outline(
        &corners,
        if solid { 1.2 } else { 1.6 },
        if solid { edge } else { fill },
    );
}

fn draw_vehicle(canvas: &mut Canvas<'_>, at: Point, size: f32) {
    let body = Rect::centred(at, size * 1.4, size * 1.1);
    canvas.fill(body, BROWN);
    canvas.fill(body.inset(1.3), BLACK);
    for (wx, wy) in [(-0.7, -0.55), (0.7, -0.55), (-0.7, 0.55), (0.7, 0.55)] {
        let wheel = Rect::centred(pt(at.x + wx * size, at.y + wy * size), 2.4, 2.4);
        canvas.fill(wheel, BROWN);
    }
}

fn draw_altitude_and_trend(canvas: &mut Canvas<'_>, at: Point, track: &TrafficTrack, scale: f32) {
    let (style, base_y) = match track.threat {
        Threat::Alert => (ALT_YELLOW, 15.0 * scale),
        Threat::Ground => (ALT_BROWN, 13.0 * scale),
        Threat::Near | Threat::Other => (ALT_WHITE, 13.0 * scale),
    };
    if let Some(above_ft) = track.above_ft {
        let hundreds = (above_ft / 100.0).round() as i32;
        let label = if hundreds == 0 {
            "00".to_owned()
        } else {
            format!("{hundreds:+03}")
        };
        let y = if hundreds >= 0 {
            at.y - base_y
        } else {
            at.y + base_y
        };
        canvas.rimmed_text(
            pt(at.x, y),
            style.sized(style.size * scale),
            (1.3, BLACK),
            &label,
        );
    }
    let vs = track.traffic.vs_fpm;
    if vs.abs() >= 500.0 {
        let colour = match track.threat {
            Threat::Alert => YELLOW,
            Threat::Ground => BROWN,
            Threat::Near | Threat::Other => WHITE,
        };
        let ax = at.x + 12.0 * scale;
        let up = vs > 0.0;
        let (y0, y1) = if up {
            (at.y + 5.0 * scale, at.y - 5.0 * scale)
        } else {
            (at.y - 5.0 * scale, at.y + 5.0 * scale)
        };
        canvas.path(&[pt(ax, y0), pt(ax, y1)], 1.4, colour);
        let head = if up {
            [
                pt(ax - 3.0 * scale, y1 + 3.0 * scale),
                pt(ax, y1),
                pt(ax + 3.0 * scale, y1 + 3.0 * scale),
            ]
        } else {
            [
                pt(ax - 3.0 * scale, y1 - 3.0 * scale),
                pt(ax, y1),
                pt(ax + 3.0 * scale, y1 - 3.0 * scale),
            ]
        };
        canvas.path(&head, 1.4, colour);
    }
}

#[cfg(test)]
mod tests;
