// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Data-link weather overlays (FIS-B): NEXRAD grids, cloud tops, advisories, lightning,
//! and METAR flags.

mod legend;

use avionics_base::earth::LatLon;
use avionics_weather::{
    Advisory, AdvisoryKind, AirmetKind, Metar, Weather, WeatherGrid, WeatherProduct,
};
use sim_glass::{Canvas, FaceId, Point, Rgba8, Text, polar, pt};
use sim1000_avionics::map::{Detail, Map, Room};

use super::Field;
use super::view::View;
use crate::colours::{AMBER, BLACK, CYAN, GAUGE_RED, MAGENTA, WHITE};

pub(super) use legend::{draw_legend, draw_page_notice, legend_rect};

const RING_GREY: Rgba8 = Rgba8::rgb(170, 172, 174);

/// Draws the inner half-range ring and cardinal ticks on the dedicated Weather Data Link page.
pub(super) fn draw_rings(canvas: &mut Canvas<'_>, field: &Field) {
    let (middle, outer) = field.ring;
    let inner = outer * 0.5;
    canvas.ring(middle, inner, 1.0, RING_GREY);
    for deg in [0.0_f32, 90.0, 180.0, 270.0] {
        let angle = deg.to_radians();
        canvas.path(
            &[
                polar(middle, inner - 3.5, angle),
                polar(middle, inner + 3.5, angle),
            ],
            1.0,
            RING_GREY,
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

/// No radar coverage tint (WXR-240 / WXR-280, about #554E60).
pub(super) const NO_COVERAGE: Rgba8 = Rgba8::rgba(85, 78, 96, 155);
/// NEXRAD precipitation colours for levels 1..=7 (WXR-249).
pub(super) const RAIN_COLOURS: [Rgba8; 7] = [
    Rgba8::rgba(107, 190, 74, 210),
    Rgba8::rgba(89, 174, 71, 215),
    Rgba8::rgba(255, 220, 44, 220),
    Rgba8::rgba(255, 220, 44, 220),
    Rgba8::rgba(249, 165, 43, 225),
    Rgba8::rgba(243, 115, 42, 230),
    Rgba8::rgba(239, 68, 39, 235),
];
/// Subtle slate-cyan tints for forecast cloud top altitude levels.
const TOPS_COLOURS: [Rgba8; 4] = [
    Rgba8::rgba(100, 128, 160, 70),
    Rgba8::rgba(120, 155, 195, 95),
    Rgba8::rgba(145, 185, 220, 120),
    Rgba8::rgba(180, 215, 240, 145),
];
/// METAR flag colours (WXR-340..345).
const VFR: Rgba8 = Rgba8::rgb(32, 190, 193);
const MVFR: Rgba8 = Rgba8::rgb(92, 177, 56);
const IFR: Rgba8 = Rgba8::rgb(185, 176, 39);
const LIFR: Rgba8 = Rgba8::rgb(146, 88, 164);
const UNKNOWN_CAT: Rgba8 = Rgba8::rgb(119, 125, 125);
const IDENT_TEXT: Text = Text::new(FaceId::Bold, 9.5, WHITE);
const ADV_TEXT: Text = Text::new(FaceId::Bold, 10.0, WHITE);
/// Light fill for closed weather advisory areas.
const SIGMET_FILL: Rgba8 = Rgba8::rgba(255, 0, 0, 28);
const AIRMET_FILL: Rgba8 = Rgba8::rgba(255, 255, 0, 20);
const CWA_FILL: Rgba8 = Rgba8::rgba(255, 0, 255, 22);
const TFR_FILL: Rgba8 = Rgba8::rgba(255, 0, 0, 32);

/// Whether a weather item's age is finite and within its broadcast validity window.
pub(super) fn is_valid(product: WeatherProduct, age_min: f64) -> bool {
    age_min.is_finite() && (0.0..=product.expires_min()).contains(&age_min)
}

/// Whether weather overlays should be rendered on this map (respecting MAP-196 at Detail 1).
fn overlays_visible(map: &Map) -> bool {
    map.weather.is_weather_page || map.detail != Detail::One
}

/// Draws raster/area weather layers (NEXRAD, cloud tops, advisories) beneath route and symbols.
pub(super) fn draw_under(canvas: &mut Canvas<'_>, view: &View, map: &Map, weather: &Weather) {
    if !overlays_visible(map) {
        return;
    }
    let badge = map.weather;
    if badge.shows_cloud_tops()
        && let Some(tops) = weather
            .cloud_tops
            .as_ref()
            .filter(|grid| is_valid(WeatherProduct::CloudTops, grid.age_min))
    {
        draw_grid(canvas, view, tops, None, tops_colour);
    }
    if badge.shows_nexrad() {
        let national = weather
            .national
            .newest
            .as_ref()
            .filter(|grid| is_valid(WeatherProduct::NationalRadar, grid.age_min));
        let regional = weather
            .regional
            .newest
            .as_ref()
            .filter(|grid| is_valid(WeatherProduct::RegionalRadar, grid.age_min));
        if let Some(grid) = national {
            draw_grid(canvas, view, grid, None, rain_colour);
        }
        if let Some(grid) = regional {
            draw_grid(canvas, view, grid, national, rain_colour);
        }
    }
    if badge.shows_advisories() {
        for advisory in &weather.advisories {
            if is_valid(advisory.kind.product(), advisory.age_min) {
                draw_advisory(canvas, view, advisory);
            }
        }
    }
}

/// Draws point weather symbols (lightning strikes and METAR flags) above the route.
pub(super) fn draw_symbols(canvas: &mut Canvas<'_>, view: &View, map: &Map, weather: &Weather) {
    if !overlays_visible(map) {
        return;
    }
    let badge = map.weather;
    if badge.shows_lightning() && is_valid(WeatherProduct::Lightning, weather.lightning.age_min) {
        for strike in &weather.lightning.of {
            if let Some(at) = view.of(*strike)
                && view.shows(at, 8.0)
            {
                draw_lightning(canvas, at);
            }
        }
    }
    if badge.shows_metar() {
        let show_ident = matches!(
            map.room,
            Room::Whole | Room::BesideColumn | Room::BesidePlan
        );
        for metar in &weather.metars {
            if is_valid(WeatherProduct::Metar, metar.age_min)
                && let Some(at) = view.of(metar.at)
                && view.shows(at, 18.0)
            {
                draw_metar_flag(canvas, at, metar, show_ident);
            }
        }
    }
}

fn rain_colour(level: u8) -> Option<Rgba8> {
    match level {
        0 => None,
        WeatherGrid::NOT_COVERED => Some(NO_COVERAGE),
        1..=7 => RAIN_COLOURS
            .get(usize::from(level).saturating_sub(1))
            .copied(),
        _ => RAIN_COLOURS.last().copied(),
    }
}

fn tops_colour(level: u8) -> Option<Rgba8> {
    if level == 0 || level == WeatherGrid::NOT_COVERED {
        return None;
    }
    let ft = f64::from(level) * Weather::TOPS_STEP_FT;
    let bucket = if ft >= 40_000.0 {
        3
    } else if ft >= 30_000.0 {
        2
    } else if ft >= 20_000.0 {
        1
    } else {
        0
    };
    TOPS_COLOURS.get(bucket).copied()
}

fn draw_grid(
    canvas: &mut Canvas<'_>,
    view: &View,
    grid: &WeatherGrid,
    fallback: Option<&WeatherGrid>,
    colour_of: fn(u8) -> Option<Rgba8>,
) {
    if grid.cell_lat_deg <= 0.0 || grid.cell_lon_deg <= 0.0 || grid.columns == 0 {
        return;
    }
    let cols = usize::from(grid.columns);
    for (row_idx, row) in grid.levels.chunks(cols).enumerate() {
        let lat0 = grid.south_west.lat_deg + row_idx as f64 * grid.cell_lat_deg;
        let lat1 = lat0 + grid.cell_lat_deg;
        for (col_idx, &level) in row.iter().enumerate() {
            let Some(colour) = colour_of(level) else {
                continue;
            };
            let lon0 = grid.south_west.lon_deg + col_idx as f64 * grid.cell_lon_deg;
            let lon1 = lon0 + grid.cell_lon_deg;
            // Per WXR-139, regional NOT_COVERED must not hide valid CONUS precipitation.
            if level == WeatherGrid::NOT_COVERED
                && let Some(conus) = fallback
            {
                let centre = LatLon {
                    lat_deg: (lat0 + lat1) * 0.5,
                    lon_deg: (lon0 + lon1) * 0.5,
                };
                if conus
                    .at(centre)
                    .is_some_and(|v| v != WeatherGrid::NOT_COVERED)
                {
                    continue;
                }
            }
            let corners = [
                LatLon {
                    lat_deg: lat0,
                    lon_deg: lon0,
                },
                LatLon {
                    lat_deg: lat0,
                    lon_deg: lon1,
                },
                LatLon {
                    lat_deg: lat1,
                    lon_deg: lon1,
                },
                LatLon {
                    lat_deg: lat1,
                    lon_deg: lon0,
                },
            ];
            let Some([p0, p1, p2, p3]) = project_quad(view, corners) else {
                continue;
            };
            if quad_visible(view, &[p0, p1, p2, p3]) {
                canvas.polygon(&[p0, p1, p2, p3], colour);
            }
        }
    }
}

fn project_quad(view: &View, corners: [LatLon; 4]) -> Option<[Point; 4]> {
    let [c0, c1, c2, c3] = corners;
    Some([view.of(c0)?, view.of(c1)?, view.of(c2)?, view.of(c3)?])
}

fn quad_visible(view: &View, pts: &[Point; 4]) -> bool {
    let min_x = pts.iter().map(|p| p.x).fold(f32::INFINITY, f32::min);
    let max_x = pts.iter().map(|p| p.x).fold(f32::NEG_INFINITY, f32::max);
    let min_y = pts.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
    let max_y = pts.iter().map(|p| p.y).fold(f32::NEG_INFINITY, f32::max);
    let bounds = view.window.inset(-40.0);
    if max_x < bounds.x || min_x > bounds.right() || max_y < bounds.y || min_y > bounds.bottom() {
        return false;
    }
    view.disc.is_none_or(|disc| {
        let cx = disc.middle.x.clamp(min_x, max_x);
        let cy = disc.middle.y.clamp(min_y, max_y);
        (cx - disc.middle.x).hypot(cy - disc.middle.y) <= disc.radius
    })
}

fn draw_advisory(canvas: &mut Canvas<'_>, view: &View, advisory: &Advisory) {
    if advisory.outline.len() < 2 {
        return;
    }
    let projected: Vec<Point> = advisory
        .outline
        .iter()
        .filter_map(|p| view.of(*p))
        .collect();
    if projected.len() < 2 {
        return;
    }
    let (edge, fill, width, label) = match advisory.kind {
        AdvisoryKind::Sigmet => (GAUGE_RED, Some(SIGMET_FILL), 2.0, "SIGMET"),
        AdvisoryKind::Airmet(AirmetKind::FreezingLevel) => (CYAN, None, 1.5, "FRZ LVL"),
        AdvisoryKind::Airmet(kind) => (AMBER, Some(AIRMET_FILL), 1.5, kind.name()),
        AdvisoryKind::CentreAdvisory => (MAGENTA, Some(CWA_FILL), 1.5, "CWA"),
        AdvisoryKind::FlightRestriction { active: true } => (GAUGE_RED, Some(TFR_FILL), 2.0, "TFR"),
        AdvisoryKind::FlightRestriction { active: false } => (AMBER, None, 1.5, "TFR"),
    };
    if !advisory.kind.is_line() && projected.len() >= 3 {
        if let Some(tint) = fill {
            canvas.polygon(&projected, tint);
        }
        canvas.outline(&projected, width, edge);
    } else {
        canvas.path(&projected, width, edge);
    }
    let sum_x: f32 = projected.iter().map(|p| p.x).sum();
    let sum_y: f32 = projected.iter().map(|p| p.y).sum();
    let mid = pt(
        sum_x / projected.len() as f32,
        sum_y / projected.len() as f32,
    );
    if view.shows(mid, 12.0) {
        canvas.edged_text(mid, ADV_TEXT.coloured(edge), BLACK, label);
    }
}

fn draw_lightning(canvas: &mut Canvas<'_>, at: Point) {
    let bolt = [
        pt(at.x + 1.5, at.y - 6.0),
        pt(at.x - 3.5, at.y + 0.5),
        pt(at.x + 0.5, at.y + 0.5),
        pt(at.x - 1.5, at.y + 6.0),
        pt(at.x + 3.5, at.y - 1.0),
        pt(at.x - 0.5, at.y - 1.0),
    ];
    canvas.outline(&bolt, 2.0, BLACK);
    canvas.polygon(&bolt, CYAN);
}

/// Flight category colour for a METAR observation per WXR-340..345.
pub(super) fn metar_colour(metar: &Metar) -> Rgba8 {
    let is_lifr =
        metar.ceiling_ft.is_some_and(|c| c < 500.0) || metar.visibility_sm.is_some_and(|v| v < 1.0);
    if is_lifr {
        return LIFR;
    }
    let is_ifr = metar.ceiling_ft.is_some_and(|c| c < 1_000.0)
        || metar.visibility_sm.is_some_and(|v| v < 3.0);
    if is_ifr {
        return IFR;
    }
    let is_mvfr = metar.ceiling_ft.is_some_and(|c| c <= 3_000.0)
        || metar.visibility_sm.is_some_and(|v| v <= 5.0);
    if is_mvfr {
        return MVFR;
    }
    if metar.ceiling_ft.is_some() || metar.visibility_sm.is_some() {
        VFR
    } else {
        UNKNOWN_CAT
    }
}

fn draw_metar_flag(canvas: &mut Canvas<'_>, at: Point, metar: &Metar, show_ident: bool) {
    let colour = metar_colour(metar);
    // Flag geometry per WXR-330: 20x2 top bar and 10x18 triangle hanging from its left end.
    let shape = [
        pt(at.x, at.y - 10.0),
        pt(at.x + 20.0, at.y - 10.0),
        pt(at.x + 20.0, at.y - 8.0),
        pt(at.x + 10.0, at.y - 8.0),
        pt(at.x, at.y + 8.0),
    ];
    canvas.outline(&shape, 2.0, BLACK);
    canvas.polygon(&shape, colour);
    if show_ident && !metar.ident.is_empty() {
        canvas.edged_text(
            pt(at.x + 10.0, at.y + 13.0),
            IDENT_TEXT,
            BLACK,
            &metar.ident,
        );
    }
}

#[cfg(test)]
mod tests;
