// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Synthetic Vision Technology (SVT) background renderer: perspective terrain, grid, horizon
//! heading ticks/labels, pathway boxes, flight path marker, airport signs, and extreme-pitch bars.

use avionics_base::earth::{LatLon, wrap_180};
use sim_glass::ConformalView;
use sim_glass::{Canvas, FaceId, LayerId, MapContent, MapView, Rect, Rgba8, Text, pt};
use sim1000_avionics::attitude_notice::AttitudeNotice;
use sim1000_avionics::flight_display::FlightDisplay;
use sim1000_avionics::flight_display::svt::{AirportCue, SvtView};
use sim1000_avionics::terrain::TerrainGrid;

use super::attitude::{self, down, steep_held};
use super::{NOSE, airspeed, altitude};
use crate::colours::{BLACK, GREEN, MAGENTA, SKY, SKY_LOW, WHITE};
use crate::screen::SCREEN;

/// Map view identifier used for the conformal host-rendered synthetic vision layer.
pub(super) const VIEW_ID: &str = "svt";
/// Lowest valid conformal camera height above mean sea level in metres (Dead Sea margin).
const MIN_HEIGHT_MSL_M: f64 = -420.0;
const METRES_PER_FOOT: f64 = 0.3048;
/// Farther from [`NOSE`] than any corner of the screen.
const FAR: f32 = 800.0;
/// Pixels per degree horizontally for non-host stylized SVT (`460 px / 29 deg`, SVT-002).
const PX_PER_DEG: f32 = 460.0 / 29.0;
/// Isotropic pixels per degree matching [`ConformalView::pixels_per_degree`] (`EYE.to_radians()`).
pub(super) const CONFORMAL_PX_PER_DEG: f32 = attitude::EYE * (core::f32::consts::PI / 180.0);
/// Maximum horizontal angle culled for horizon heading ticks and airport signs.
const MAX_HDG_DEG_STYLIZED: f64 = 32.0;
const MAX_SIGN_DEG_STYLIZED: f64 = 34.0;
const MAX_ANGLE_DEG_CONFORMAL: f64 = 55.0;
/// Reversionary left field-of-view limit in degrees (`SVT-003`).
const REV_LEFT_DEG: f32 = 21.5;
/// Topographic distance-shaded terrain bands below the horizon (`SVT-004`).
const TERRAIN_BANDS: [(f32, Rgba8); 4] = [
    (0.0, Rgba8::rgb(122, 104, 72)),
    (2.5, Rgba8::rgb(104, 92, 52)),
    (7.0, Rgba8::rgb(74, 86, 42)),
    (16.0, Rgba8::rgb(46, 68, 32)),
];
/// Subtle perspective grid line colour on terrain (`SVT-007`).
const GRID_LINE: Rgba8 = Rgba8::rgba(22, 30, 18, 96);
/// Half-width and half-height of enroute pathway boxes, feet (`SVT-024`).
const PATH_HALF_W_FT: f64 = 350.0;
const PATH_HALF_H_FT: f64 = 100.0;
const FT_PER_NM: f64 = 6_076.115;
/// Extreme pitch sky/ground edge bar height (`SVT-069`, `SVT-070`).
const EDGE_BAR_H: f32 = 10.0;
const EDGE_BROWN: Rgba8 = Rgba8::rgb(120, 74, 24);
const EDGE_BLUE: Rgba8 = Rgba8::rgb(28, 86, 232);
const HDG_TEXT: Text = Text::new(FaceId::Bold, 11.0, WHITE);
const APT_TEXT: Text = Text::new(FaceId::Bold, 10.0, WHITE);
const SIGN_BG: Rgba8 = Rgba8::rgb(12, 16, 20);
const RIM: (f32, Rgba8) = (1.3, BLACK);

/// Whether a screen x coordinate overlaps the airspeed or altitude tape (`SVT-019`, `SVT-023`).
pub(super) fn overlaps_tape(x: f32, half_w: f32) -> bool {
    let air = airspeed::FIELD;
    let alt = altitude::FIELD;
    let hits = |r: Rect| x + half_w >= r.x && x - half_w <= r.right();
    hits(air) || hits(alt)
}

/// Perspective range rings used when projecting resident DEM terrain ridges (far to near, NM).
const RELIEF_RINGS_NM: [f64; 7] = [10.0, 7.5, 5.5, 3.8, 2.5, 1.5, 0.8];
/// Bearing sample step across the synthetic view horizontal field (degrees).
const RELIEF_HALF_DEG: i32 = 36;
const RELIEF_STEP_DEG: i32 = 3;
/// Terrain caution and warning shading matching `TER-015` (relative to ownship altitude).
const RELIEF_WARNING: Rgba8 = Rgba8::rgb(212, 38, 34);
const RELIEF_CAUTION: Rgba8 = Rgba8::rgb(228, 206, 28);
const RELIEF_RIDGE: Rgba8 = Rgba8::rgba(18, 26, 16, 130);

/// Builds the conformal host terrain request while synthetic vision is active and valid.
pub(super) fn ground(shown: &FlightDisplay) -> Option<MapView> {
    let svt = &shown.over_ground.svt;
    if !svt.active
        || matches!(
            shown.attitude_notice,
            Some(AttitudeNotice::StandStill | AttitudeNotice::WingsLevel)
        )
    {
        return None;
    }
    let pitch_deg = shown.attitude.pitch.valid()?.0;
    let bank_deg = shown.attitude.bank.valid()?.0;
    let lat_deg = svt.lat_deg?;
    let lon_deg = svt.lon_deg?;
    let heading_true_deg = svt.heading_true_deg?;
    let height_msl_m = svt.geo_alt_ft.filter(|v| v.is_finite()).or(svt.alt_ft)? * METRES_PER_FOOT;
    if ![
        pitch_deg,
        bank_deg,
        lat_deg,
        lon_deg,
        heading_true_deg,
        height_msl_m,
    ]
    .into_iter()
    .all(f64::is_finite)
        || height_msl_m < MIN_HEIGHT_MSL_M
    {
        return None;
    }
    Some(MapView {
        id: VIEW_ID.to_owned(),
        rect: SCREEN,
        content: MapContent::Conformal(ConformalView {
            lat_deg,
            lon_deg,
            height_msl_m,
            heading_true_deg,
            pitch_deg,
            bank_deg,
            pixels_per_degree: f64::from(attitude::EYE).to_radians(),
            boresight: [f64::from(NOSE.x), f64::from(NOSE.y)],
        }),
    })
}

/// Draws the perspective SVT background inside the rotated horizon frame (`LayerId::Background`).
pub(super) fn draw_backdrop(
    canvas: &mut Canvas<'_>,
    pitch: f32,
    turned: f32,
    svt: Option<&SvtView>,
    terrain: &TerrainGrid,
) {
    let line = down(pitch).clamp(-FAR, FAR);
    let band = |top: f32, foot: f32| Rect::new(-FAR, top, 2.0 * FAR, (foot - top).max(0.0));
    let [_, _, _, (_, deepest_col)] = TERRAIN_BANDS;
    if let Some(edge) = steep_held(line, turned) {
        let is_pitch_up = edge > 0.0;
        canvas.fill(band(-FAR, edge), if is_pitch_up { SKY } else { SKY_LOW });
        canvas.fill(band(edge, FAR), deepest_col);
        return;
    }
    canvas.shade(band(-FAR, line), SKY, SKY_LOW);
    // Distance-shaded topographic bands from horizon downward (fallback and base floor).
    for [(a_deg, a_col), (b_deg, b_col)] in TERRAIN_BANDS.array_windows() {
        let top = down(pitch + a_deg).clamp(line, FAR);
        let foot = down(pitch + b_deg).clamp(line, FAR);
        if foot > top {
            canvas.shade(band(top, foot), *a_col, *b_col);
        }
    }
    let deepest = down(pitch + 16.0).clamp(line, FAR);
    canvas.fill(band(deepest, FAR), deepest_col);
    let drew_dem = svt.is_some_and(|view| draw_terrain_relief(canvas, pitch, view, terrain));
    if !drew_dem {
        draw_terrain_grid(canvas, pitch, line);
    }
    // Crisp white zero-pitch line across the whole display (SVT-015).
    canvas.line(pt(-FAR, line), pt(FAR, line), 2.0, WHITE);
}

/// Projects resident DEM elevations as painter's-algorithm terrain ridges with caution/warning
/// shading. Returns `false` when no DEM data or ownship state is available.
fn draw_terrain_relief(
    canvas: &mut Canvas<'_>,
    pitch: f32,
    svt: &SvtView,
    terrain: &TerrainGrid,
) -> bool {
    let (Some(origin), Some(heading_deg), Some(alt_ft)) =
        (terrain.origin, svt.heading_deg, svt.alt_ft)
    else {
        return false;
    };
    if !terrain.has_data {
        return false;
    }
    let cos_lat = origin.lat_deg.to_radians().cos().abs().max(0.15);
    let mut drew_any = false;
    for (ring_idx, &dist_nm) in RELIEF_RINGS_NM.iter().enumerate() {
        let depth_t = ring_idx as f32 / (RELIEF_RINGS_NM.len().saturating_sub(1)) as f32;
        let mut ridge: Vec<(f32, f32, f64)> = Vec::with_capacity(25);
        let mut az_i = -RELIEF_HALF_DEG;
        while az_i <= RELIEF_HALF_DEG {
            let az_deg = f64::from(az_i);
            let brg_rad = (heading_deg + az_deg).to_radians();
            let probe = LatLon {
                lat_deg: origin.lat_deg + (dist_nm * brg_rad.cos()) / 60.0,
                lon_deg: origin.lon_deg + (dist_nm * brg_rad.sin()) / (60.0 * cos_lat),
            };
            if let Some(elev_ft) = terrain.sample_ft(probe) {
                let elev_deg = ((elev_ft - alt_ft) / (dist_nm * FT_PER_NM))
                    .atan()
                    .to_degrees() as f32;
                let x = az_deg as f32 * PX_PER_DEG;
                let y = down(pitch - elev_deg).clamp(-FAR, FAR);
                ridge.push((x, y, elev_ft));
            }
            az_i += RELIEF_STEP_DEG;
        }
        if ridge.len() < 2 {
            continue;
        }
        drew_any = true;
        for [(x0, y0, e0), (x1, y1, e1)] in ridge.array_windows() {
            let avg_elev = (*e0 + *e1) * 0.5;
            let colour = relief_colour(avg_elev, alt_ft, depth_t);
            let quad = [pt(*x0, *y0), pt(*x1, *y1), pt(*x1, FAR), pt(*x0, FAR)];
            canvas.polygon(&quad, colour);
            canvas.line(pt(*x0, *y0), pt(*x1, *y1), 1.2, RELIEF_RIDGE);
        }
    }
    drew_any
}

/// Topographic + relative-clearance colour for a projected terrain ridge quad (`TER-015`).
fn relief_colour(elev_ft: f64, alt_ft: f64, depth_t: f32) -> Rgba8 {
    let diff = elev_ft - alt_ft;
    if diff >= -100.0 {
        return RELIEF_WARNING;
    }
    if diff >= -1_000.0 {
        return RELIEF_CAUTION;
    }
    let (r, g, b) = if elev_ft >= 6_000.0 {
        (134.0_f32, 112.0, 82.0)
    } else if elev_ft >= 3_000.0 {
        (108.0, 98.0, 58.0)
    } else if elev_ft >= 1_000.0 {
        (76.0, 96.0, 46.0)
    } else {
        (46.0, 74.0, 36.0)
    };
    let shade = 0.72 + 0.28 * depth_t;
    Rgba8::rgb((r * shade) as u8, (g * shade) as u8, (b * shade) as u8)
}

/// Draws perspective north-south and east-west grid lines receding to the horizon (`SVT-007`).
fn draw_terrain_grid(canvas: &mut Canvas<'_>, pitch: f32, line: f32) {
    for k in -10_i32..=10 {
        let fan_x = k as f32 * 95.0;
        canvas.line(pt(0.0, line), pt(fan_x, FAR), 1.0, GRID_LINE);
    }
    for deg in [1.0_f32, 2.2, 4.0, 6.5, 10.0, 15.0, 22.0, 32.0] {
        let y = down(pitch + deg);
        if y > line + 2.0 && y < FAR {
            canvas.line(pt(-FAR, y), pt(FAR, y), 1.0, GRID_LINE);
        }
    }
}

/// Draws overlays that sit on the synthetic view behind the PFD attitude/tape instruments.
pub(super) fn draw_overlays(
    canvas: &mut Canvas<'_>,
    svt: &SvtView,
    pitch: f32,
    bank: f32,
    host_svt: bool,
) {
    let px_per_deg = if host_svt {
        CONFORMAL_PX_PER_DEG
    } else {
        PX_PER_DEG
    };
    let fov_left = if svt.is_reversion {
        NOSE.x - REV_LEFT_DEG * px_per_deg
    } else {
        0.0
    };
    let fov_rect = Rect::new(fov_left, 0.0, SCREEN.w - fov_left, SCREEN.h);
    let turned = -bank.to_radians();
    canvas.clipped(fov_rect, |canvas| {
        canvas.layer(LayerId::Background);
        draw_extreme_bars(canvas, pitch, turned);
        // Pathway boxes and horizon heading ticks rotate with the horizon so they tilt with the
        // Earth and avoid `tan(bank)` divergence near ±90° bank.
        canvas.placed(NOSE, turned, |canvas| {
            if svt.shows_pathways() {
                draw_pathways(canvas, svt, pitch, px_per_deg);
            }
            if svt.shows_heading_labels()
                && let Some(hdg) = svt.heading_deg
            {
                let max_deg = if host_svt {
                    MAX_ANGLE_DEG_CONFORMAL
                } else {
                    MAX_HDG_DEG_STYLIZED
                };
                draw_horizon_heading(canvas, hdg, pitch, turned, (px_per_deg, max_deg));
            }
        });
        if svt.shows_airport_sign()
            && let Some(cue) = svt.airport_cue
            && let Some(hdg) = svt.heading_deg
        {
            let max_deg = if host_svt {
                MAX_ANGLE_DEG_CONFORMAL
            } else {
                MAX_SIGN_DEG_STYLIZED
            };
            let own_alt_ft = svt.geo_alt_ft.filter(|v| v.is_finite()).or(svt.alt_ft);
            draw_airport_sign(canvas, cue, hdg, own_alt_ft, pitch, (px_per_deg, max_deg));
        }
        if svt.shows_flight_path_marker() {
            draw_flight_path_marker(canvas, svt, pitch, px_per_deg);
        }
    });
}

/// Brown earth bar or blue sky bar at the display edge during extreme pitch (`SVT-069`/`070`).
fn draw_extreme_bars(canvas: &mut Canvas<'_>, pitch: f32, turned: f32) {
    let line = down(pitch).clamp(-FAR, FAR);
    let Some(edge) = steep_held(line, turned) else {
        return;
    };
    if edge > 0.0 {
        canvas.fill(
            Rect::new(0.0, SCREEN.h - EDGE_BAR_H, SCREEN.w, EDGE_BAR_H),
            EDGE_BROWN,
        );
    } else {
        canvas.fill(Rect::new(0.0, 0.0, SCREEN.w, EDGE_BAR_H), EDGE_BLUE);
    }
}

/// Draws horizon heading ticks every 10° and figures every 30° inside the rotated horizon frame,
/// masking labels and ticks clear of the screen-space airspeed and altitude tapes (`SVT-022`/`023`).
fn draw_horizon_heading(
    canvas: &mut Canvas<'_>,
    heading_deg: f64,
    pitch: f32,
    turned: f32,
    (px_per_deg, max_deg): (f32, f64),
) {
    let line = down(pitch);
    let (sin, cos) = turned.sin_cos();
    let horizon_screen_y = NOSE.y + line;
    if !(20.0..=SCREEN.h - 60.0).contains(&horizon_screen_y) {
        return;
    }
    for step in 0..36_u16 {
        let tick_deg = f64::from(step) * 10.0;
        let delta = wrap_180(tick_deg - heading_deg);
        if delta.abs() > max_deg {
            continue;
        }
        let rx = delta as f32 * px_per_deg;
        let is_major = step.is_multiple_of(3);
        let half_w = if is_major { 16.0 } else { 4.0 };
        let screen_x = NOSE.x + rx * cos - line * sin;
        if overlaps_tape(screen_x, half_w) {
            continue;
        }
        let len = if is_major { 9.0 } else { 5.0 };
        canvas.line(pt(rx, line), pt(rx, line - len), 1.6, WHITE);
        if is_major {
            let label = format!("{:03}", if step == 0 { 360 } else { step * 10 });
            canvas.rimmed_text(pt(rx, line - len - 8.0), HDG_TEXT, RIM, &label);
        }
    }
}

/// Draws wireframe perspective pathway boxes in the rotated horizon frame (`SVT-024..031`).
fn draw_pathways(canvas: &mut Canvas<'_>, svt: &SvtView, pitch: f32, px_per_deg: f32) {
    let colour = if svt.active_leg_magenta {
        MAGENTA
    } else {
        GREEN
    };
    let xtk_ft = svt.cross_track_nm.unwrap_or(0.0) * FT_PER_NM;
    let alt_off_ft = match (svt.pathway_target_alt_ft, svt.alt_ft) {
        (Some(target), Some(own)) => target - own,
        _ => 0.0,
    };
    canvas.clipped(Rect::new(-520.0, -230.0, 1040.0, 380.0), |canvas| {
        for (idx, dist_nm) in [0.45_f64, 0.90, 1.35, 1.80].iter().enumerate() {
            let dist_ft = dist_nm * FT_PER_NM;
            let cx_deg = -(xtk_ft / dist_ft).atan().to_degrees() as f32;
            let cy_deg = (alt_off_ft / dist_ft).atan().to_degrees() as f32;
            let hw_deg = (PATH_HALF_W_FT / dist_ft).atan().to_degrees() as f32;
            let hh_deg = (PATH_HALF_H_FT / dist_ft).atan().to_degrees() as f32;
            let cx = cx_deg * px_per_deg;
            let cy = down(pitch - cy_deg);
            let hw = hw_deg * px_per_deg;
            let hh = (down(pitch - (cy_deg - hh_deg)) - cy).abs().max(6.0);
            let alpha = (235_u8).saturating_sub(idx as u8 * 40);
            let stroke = Rgba8::rgba(colour.r, colour.g, colour.b, alpha);
            let width = (2.0 - idx as f32 * 0.2).max(1.0);
            canvas.frame(
                Rect::new(cx - hw, cy - hh, hw * 2.0, hh * 2.0),
                width,
                stroke,
            );
        }
    });
}

/// Draws the green velocity-vector flight path marker (`SVT-020`, `SVT-021`).
fn draw_flight_path_marker(canvas: &mut Canvas<'_>, svt: &SvtView, pitch: f32, px_per_deg: f32) {
    let x = (NOSE.x + svt.flight_path_drift_deg as f32 * px_per_deg).clamp(40.0, SCREEN.w - 40.0);
    let dy = down(pitch - svt.flight_path_pitch_deg as f32);
    let y = (NOSE.y + dy).clamp(50.0, SCREEN.h - 90.0);
    let r = 9.0;
    let centre = pt(x, y);
    canvas.ring(centre, r, 3.2, BLACK);
    canvas.line(pt(x - r - 11.0, y), pt(x - r, y), 3.2, BLACK);
    canvas.line(pt(x + r, y), pt(x + r + 11.0, y), 3.2, BLACK);
    canvas.line(pt(x, y - r), pt(x, y - r - 8.0), 3.2, BLACK);
    canvas.ring(centre, r, 1.8, GREEN);
    canvas.line(pt(x - r - 11.0, y), pt(x - r, y), 1.8, GREEN);
    canvas.line(pt(x + r, y), pt(x + r + 11.0, y), 1.8, GREEN);
    canvas.line(pt(x, y - r), pt(x, y - r - 8.0), 1.8, GREEN);
}

/// Draws an airport sign flag projected along the horizon, clear of tapes (`SVT-016..019`).
fn draw_airport_sign(
    canvas: &mut Canvas<'_>,
    cue: AirportCue,
    heading_deg: f64,
    own_alt_ft: Option<f64>,
    pitch: f32,
    (px_per_deg, max_deg): (f32, f64),
) {
    let delta = wrap_180(cue.bearing_deg - heading_deg);
    if delta.abs() > max_deg {
        return;
    }
    let x = NOSE.x + delta as f32 * px_per_deg;
    if overlaps_tape(x, 26.0) {
        return;
    }
    let elev_deg = match own_alt_ft {
        Some(alt) if cue.distance_nm > 0.1 => ((cue.elevation_ft - alt)
            / (cue.distance_nm * FT_PER_NM))
            .atan()
            .to_degrees() as f32,
        _ => 0.0,
    };
    let foot_y = (NOSE.y + down(pitch - elev_deg)).clamp(60.0, SCREEN.h - 100.0);
    let stem_top = foot_y - 26.0;
    canvas.line(pt(x, foot_y), pt(x, stem_top), 1.8, WHITE);
    if cue.shows_ident() {
        let raw = core::str::from_utf8(&cue.ident)
            .unwrap_or("")
            .trim_end_matches([' ', '\0']);
        let w = (canvas.width(APT_TEXT, raw) + 10.0).max(34.0);
        let plate = Rect::new(x - w * 0.5, stem_top - 16.0, w, 16.0);
        canvas.rounded(plate, 2.0, Some(SIGN_BG), Some((1.2, WHITE)));
        canvas.text(plate.centre(), APT_TEXT, raw);
    } else {
        let plate = Rect::new(x - 10.0, stem_top - 10.0, 20.0, 10.0);
        canvas.rounded(plate, 2.0, Some(SIGN_BG), Some((1.2, WHITE)));
    }
}

#[cfg(test)]
mod tests;
