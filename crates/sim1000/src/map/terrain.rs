// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Drawing relative terrain legends, status plates, hazard annunciations, and impact areas.

use avionics_base::earth::LatLon;
use sim_glass::{Canvas, FaceId, Rect, Rgba8, Text, polar, pt};
use sim1000_avionics::map::{Map, Room};
use sim1000_avionics::terrain::{
    AlertLevel, TERRAIN_SIDE, TerrainBadge, TerrainGrid, TerrainOverlayMode,
};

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

/// Draws the inner half-range ring and cardinal ticks on the dedicated `Terrain-SVS` page.
pub(super) fn draw_rings(canvas: &mut Canvas<'_>, field: &Field) {
    let (middle, outer) = field.ring;
    let inner = outer * 0.5;
    canvas.ring(middle, inner, 1.0, GREY);
    for deg in [0.0_f32, 90.0, 180.0, 270.0] {
        let angle = deg.to_radians();
        canvas.path(
            &[
                polar(middle, inner - 3.5, angle),
                polar(middle, inner + 3.5, angle),
            ],
            1.0,
            GREY,
        );
        canvas.path(
            &[
                polar(middle, outer - 5.0, angle),
                polar(middle, outer, angle),
            ],
            1.5,
            WHITE,
        );
    }
}

/// Whether `draw_grid` should paint resident terrain elevation cells for `map`.
///
/// Suppresses the coarse 2D `Topo` grid when smooth host MapLibre topography is already rendered
/// underneath; always keeps `Relative` clearance cells and the dedicated `Terrain-SVS` page.
pub(super) fn should_draw_grid(map: &Map, grid: &TerrainGrid, host_maps: bool) -> bool {
    let Some(badge) = map.terrain else {
        return false;
    };
    if !grid.has_data || badge.overlay == TerrainOverlayMode::Off {
        return false;
    }
    !(host_maps && !map.is_terrain && badge.overlay == TerrainOverlayMode::Topo)
}

/// Draws resident relative (`TER-014`/`TER-015`) or topographic terrain elevation cells.
pub(super) fn draw_grid(
    canvas: &mut Canvas<'_>,
    view: &View,
    map: &Map,
    grid: &TerrainGrid,
    host_maps: bool,
) {
    if !should_draw_grid(map, grid, host_maps) {
        return;
    }
    let Some(badge) = map.terrain else {
        return;
    };
    let own_alt_ft = badge
        .ground_ft
        .zip(badge.clearance_ft)
        .map(|(g, agl)| f64::from(g + agl));
    let half_lat = grid.step_lat_deg * 0.5;
    let half_lon = grid.step_lon_deg * 0.5;
    for row in 0..TERRAIN_SIDE {
        for col in 0..TERRAIN_SIDE {
            let (Some(center), Some(elev_ft)) =
                (grid.cell_center(row, col), grid.cell_ft(row, col))
            else {
                continue;
            };
            let Some(colour) = cell_colour(badge, elev_ft, own_alt_ft) else {
                continue;
            };
            let corners = [
                LatLon {
                    lat_deg: center.lat_deg - half_lat,
                    lon_deg: center.lon_deg - half_lon,
                },
                LatLon {
                    lat_deg: center.lat_deg - half_lat,
                    lon_deg: center.lon_deg + half_lon,
                },
                LatLon {
                    lat_deg: center.lat_deg + half_lat,
                    lon_deg: center.lon_deg + half_lon,
                },
                LatLon {
                    lat_deg: center.lat_deg + half_lat,
                    lon_deg: center.lon_deg - half_lon,
                },
            ];
            let [c0, c1, c2, c3] = corners;
            let (Some(p0), Some(p1), Some(p2), Some(p3)) =
                (view.of(c0), view.of(c1), view.of(c2), view.of(c3))
            else {
                continue;
            };
            let quad = [p0, p1, p2, p3];
            if quad.iter().any(|p| view.shows(*p, 40.0)) {
                canvas.polygon(&quad, colour);
            }
        }
    }
}

fn cell_colour(badge: TerrainBadge, elev_ft: f64, own_alt_ft: Option<f64>) -> Option<Rgba8> {
    match badge.overlay {
        TerrainOverlayMode::Off => None,
        TerrainOverlayMode::Topo => Some(if elev_ft >= 6_000.0 {
            Rgba8::rgba(148, 118, 86, 175)
        } else if elev_ft >= 3_000.0 {
            Rgba8::rgba(116, 108, 64, 165)
        } else if elev_ft >= 1_000.0 {
            Rgba8::rgba(74, 102, 52, 155)
        } else {
            Rgba8::rgba(46, 78, 42, 145)
        }),
        TerrainOverlayMode::Relative => {
            let own = own_alt_ft?;
            let diff = elev_ft - own;
            if badge.on_ground {
                (diff >= 400.0).then_some(Rgba8::rgba(220, 32, 32, 195))
            } else if diff >= -100.0 {
                Some(Rgba8::rgba(220, 32, 32, 195))
            } else if diff >= -1_000.0 {
                Some(Rgba8::rgba(235, 220, 20, 180))
            } else if diff >= -2_000.0 {
                Some(Rgba8::rgba(42, 168, 42, 155))
            } else {
                None
            }
        }
    }
}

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
pub(super) fn draw_status(canvas: &mut Canvas<'_>, field: &Field, map: &Map, grid: &TerrainGrid) {
    let Some(badge) = map.terrain else {
        return;
    };
    let small = matches!(map.room, Room::Inset | Room::InsetAtRight | Room::Compass);
    if map.is_terrain && !small {
        draw_legend(canvas, field.window, badge);
        draw_page_status(canvas, field.window, badge, grid);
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
    } else if map.is_terrain && !small {
        let notice = if badge.uncharted {
            Some(("UNCHARTED TERRAIN", YELLOW))
        } else if !grid.has_data && !badge.has_data {
            Some(("NO TERRAIN DATA", AMBER))
        } else {
            None
        };
        if let Some((text, colour)) = notice {
            let rect = Rect::centred(
                pt(field.ring.0.x, field.window.bottom() - 26.0),
                178.0,
                20.0,
            );
            canvas.rounded(rect, 3.0, Some(BLACK), Some((1.0, colour)));
            canvas.text(
                rect.centre(),
                BANNER_TEXT.sized(10.0).coloured(colour),
                text,
            );
        }
    }
}

fn draw_page_status(canvas: &mut Canvas<'_>, win: Rect, badge: TerrainBadge, grid: &TerrainGrid) {
    let rect = Rect::new(win.right() - 88.0, win.y + 128.0, 80.0, 62.0);
    canvas.rounded(rect, 4.0, Some(DARK), Some((1.0, GREY)));
    let (state, state_col) = if badge.testing {
        ("TEST", CYAN)
    } else if badge.is_inhibited {
        ("INHIB", AMBER)
    } else if let Some(alert) = badge.alert {
        if alert.level == AlertLevel::Warning {
            ("WARN", BAND_RED)
        } else {
            ("CAUT", YELLOW)
        }
    } else {
        ("NORM", BAND_GREEN)
    };
    let cx = rect.x + 40.0;
    canvas.text(
        pt(cx, rect.y + 11.0),
        LEGEND_TEXT.coloured(state_col),
        state,
    );
    let ter_line = badge
        .ground_ft
        .map_or_else(|| "TER ---".to_owned(), |ft| format!("TER {ft}"));
    let agl_line = badge
        .clearance_ft
        .map_or_else(|| "AGL ---".to_owned(), |ft| format!("AGL {ft}"));
    let has_db = badge.has_data || grid.has_data;
    let (db_text, db_col) = if has_db {
        ("DB OK", WHITE)
    } else {
        ("NO DB", AMBER)
    };
    canvas.text(pt(cx, rect.y + 25.0), LEGEND_TEXT, &ter_line);
    canvas.text(pt(cx, rect.y + 39.0), LEGEND_TEXT, &agl_line);
    canvas.text(pt(cx, rect.y + 52.0), LEGEND_TEXT.coloured(db_col), db_text);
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
