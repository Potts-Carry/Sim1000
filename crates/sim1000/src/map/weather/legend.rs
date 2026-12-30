// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! FIS-B weather legend, NEXRAD colour ramp, and product age/expiration box.

use avionics_weather::{Weather, WeatherProduct};
use sim_glass::{Align, Canvas, FaceId, Rect, Rgba8, Text, pt};
use sim1000_avionics::map::{Map, Room};

use super::super::Field;
use super::{NO_COVERAGE, RAIN_COLOURS, is_valid};
use crate::colours::{AMBER, CYAN, GAUGE_RED, LABEL, WHITE};

const BOX_BG: Rgba8 = Rgba8::rgb(14, 18, 22);
const BOX_EDGE: Rgba8 = Rgba8::rgb(118, 124, 130);
const HEAD_TEXT: Text = Text::new(FaceId::Bold, 10.5, CYAN);
const ROW_TEXT: Text = Text::new(FaceId::Bold, 10.0, WHITE);
const SMALL_TEXT: Text = Text::new(FaceId::Regular, 8.5, LABEL);

/// Maximum width of the full legend box on MFD pages.
const FULL_BOX_W: f32 = 170.0;
/// Maximum width of the compact age box on PFD inset maps.
const INSET_BOX_W: f32 = 98.0;

/// Area reserved for the weather legend/age box so waypoint labels stay clear of it.
pub(in crate::map) fn legend_rect(window: Rect, map: &Map) -> Option<Rect> {
    if !map.weather.shows_legend() || map.room == Room::Compass {
        return None;
    }
    match map.room {
        Room::Whole | Room::BesideColumn | Room::BesidePlan => {
            let shown_rows = if map.weather.is_weather_page {
                6
            } else {
                [
                    map.weather.shows_nexrad(),
                    map.weather.shows_metar(),
                    map.weather.shows_lightning(),
                    map.weather.shows_cloud_tops(),
                    map.weather.shows_advisories(),
                ]
                .into_iter()
                .filter(|on| *on)
                .count()
            };
            let h = 44.0 + shown_rows as f32 * 14.0 + 4.0;
            Some(Rect::new(
                window.right() - FULL_BOX_W - 8.0,
                window.y + 8.0,
                FULL_BOX_W,
                h,
            ))
        }
        Room::Inset | Room::InsetAtRight => Some(Rect::new(
            window.right() - INSET_BOX_W - 4.0,
            window.y + 4.0,
            INSET_BOX_W,
            56.0,
        )),
        Room::Compass => None,
    }
}

/// Draws the FIS-B legend, NEXRAD ramp, and product age/expiration status box.
pub(in crate::map) fn draw_legend(
    canvas: &mut Canvas<'_>,
    window: Rect,
    map: &Map,
    weather: Option<&Weather>,
) {
    let Some(rect) = legend_rect(window, map) else {
        return;
    };
    let is_compact = matches!(map.room, Room::Inset | Room::InsetAtRight);
    canvas.rounded(rect, 4.0, Some(BOX_BG), Some((1.0, BOX_EDGE)));
    if is_compact {
        draw_compact_legend(canvas, rect, weather);
    } else {
        draw_full_legend(canvas, rect, map, weather);
    }
}

fn draw_rain_ramp(canvas: &mut Canvas<'_>, rect: Rect) {
    let ramp_y = rect.y + 20.0;
    let [light, _, moderate, _, _, heavy, extreme] = RAIN_COLOURS;
    let swatches = [
        (light, "LT"),
        (moderate, "MD"),
        (heavy, "HV"),
        (extreme, "EX"),
        (NO_COVERAGE, "NC"),
    ];
    let step = (rect.w - 14.0) / swatches.len() as f32;
    for (idx, (colour, label)) in swatches.iter().enumerate() {
        let sx = rect.x + 7.0 + idx as f32 * step;
        canvas.fill(Rect::new(sx, ramp_y, step - 3.0, 7.0), *colour);
        canvas.text(
            pt(sx + (step - 3.0) * 0.5, ramp_y + 13.0),
            SMALL_TEXT,
            label,
        );
    }
}

fn draw_full_legend(canvas: &mut Canvas<'_>, rect: Rect, map: &Map, weather: Option<&Weather>) {
    canvas.text(
        pt(rect.centre().x, rect.y + 9.0),
        HEAD_TEXT,
        "FIS-B WEATHER",
    );
    draw_rain_ramp(canvas, rect);
    let nxrd_age = radar_age(weather);
    let adv_age = advisory_age(weather);
    let mut y = rect.y + 47.0;
    let rows = [
        (
            "NEXRAD",
            WeatherProduct::RegionalRadar,
            nxrd_age,
            map.weather.shows_nexrad(),
        ),
        (
            "METAR",
            WeatherProduct::Metar,
            weather.and_then(|wx| wx.age_min(WeatherProduct::Metar)),
            map.weather.shows_metar(),
        ),
        (
            "LTNG",
            WeatherProduct::Lightning,
            weather.and_then(|wx| wx.age_min(WeatherProduct::Lightning)),
            map.weather.shows_lightning(),
        ),
        (
            "CLD TOP",
            WeatherProduct::CloudTops,
            weather.and_then(|wx| wx.age_min(WeatherProduct::CloudTops)),
            map.weather.shows_cloud_tops(),
        ),
        (
            "SIG/AIR",
            WeatherProduct::Sigmet,
            adv_age,
            map.weather.shows_advisories(),
        ),
    ];
    for (name, product, age, shown) in rows {
        if !shown && !map.weather.is_weather_page {
            continue;
        }
        let (status, colour) = age_badge(product, age);
        canvas.runs(pt(rect.x + 8.0, y), Align::Left, &[(ROW_TEXT, name)]);
        canvas.runs(
            pt(rect.right() - 8.0, y),
            Align::Right,
            &[(ROW_TEXT.coloured(colour), status.as_str())],
        );
        y += 14.0;
    }
    if map.weather.is_weather_page {
        let (status, colour) = link_summary(weather);
        canvas.runs(pt(rect.x + 8.0, y), Align::Left, &[(ROW_TEXT, "FIS-B")]);
        canvas.runs(
            pt(rect.right() - 8.0, y),
            Align::Right,
            &[(ROW_TEXT.coloured(colour), status.as_str())],
        );
    }
}

/// Draws a clear status plate when the dedicated Weather Data Link page has no live FIS-B data.
pub(in crate::map) fn draw_page_notice(
    canvas: &mut Canvas<'_>,
    field: &Field,
    map: &Map,
    weather: Option<&Weather>,
) {
    let small = matches!(map.room, Room::Inset | Room::InsetAtRight | Room::Compass);
    if !map.weather.is_weather_page || small || has_valid_data(weather) {
        return;
    }
    let rect = Rect::centred(
        pt(field.ring.0.x, field.window.bottom() - 28.0),
        164.0,
        22.0,
    );
    canvas.rounded(rect, 3.0, Some(BOX_BG), Some((1.0, AMBER)));
    canvas.text(rect.centre(), ROW_TEXT.coloured(AMBER), "NO FIS-B WX DATA");
}

fn has_valid_data(weather: Option<&Weather>) -> bool {
    let Some(wx) = weather else {
        return false;
    };
    let radar = radar_age(Some(wx)).is_some_and(|a| {
        is_valid(WeatherProduct::RegionalRadar, a) || is_valid(WeatherProduct::NationalRadar, a)
    });
    let metar = wx
        .age_min(WeatherProduct::Metar)
        .is_some_and(|a| is_valid(WeatherProduct::Metar, a));
    let ltng = wx
        .age_min(WeatherProduct::Lightning)
        .is_some_and(|a| is_valid(WeatherProduct::Lightning, a));
    let tops = wx
        .age_min(WeatherProduct::CloudTops)
        .is_some_and(|a| is_valid(WeatherProduct::CloudTops, a));
    let adv = advisory_age(Some(wx)).is_some_and(|a| is_valid(WeatherProduct::Sigmet, a));
    radar || metar || ltng || tops || adv
}

fn link_summary(weather: Option<&Weather>) -> (String, Rgba8) {
    let Some(wx) = weather.filter(|_| has_valid_data(weather)) else {
        return ("NO DATA".to_owned(), AMBER);
    };
    let total = wx.metars.len() + wx.advisories.len() + usize::from(!wx.lightning.of.is_empty());
    if total > 0 {
        (format!("OK ({total})"), WHITE)
    } else {
        ("OK".to_owned(), WHITE)
    }
}

fn draw_compact_legend(canvas: &mut Canvas<'_>, rect: Rect, weather: Option<&Weather>) {
    canvas.text(
        pt(rect.centre().x, rect.y + 9.0),
        HEAD_TEXT.sized(9.0),
        "FIS-B",
    );
    let [_, _, moderate, _, _, _, _] = RAIN_COLOURS;
    let rows = [
        (
            "NXRD",
            WeatherProduct::RegionalRadar,
            radar_age(weather),
            moderate,
        ),
        (
            "MTR",
            WeatherProduct::Metar,
            weather.and_then(|wx| wx.age_min(WeatherProduct::Metar)),
            Rgba8::rgb(32, 190, 193),
        ),
        (
            "LTNG",
            WeatherProduct::Lightning,
            weather.and_then(|wx| wx.age_min(WeatherProduct::Lightning)),
            CYAN,
        ),
    ];
    let mut y = rect.y + 22.0;
    for (name, product, age, icon) in rows {
        let (status, colour) = age_badge(product, age);
        let style = ROW_TEXT.sized(8.5);
        canvas.fill(Rect::new(rect.x + 5.0, y - 2.5, 5.0, 5.0), icon);
        canvas.runs(pt(rect.x + 13.0, y), Align::Left, &[(style, name)]);
        canvas.runs(
            pt(rect.right() - 5.0, y),
            Align::Right,
            &[(style.coloured(colour), status.as_str())],
        );
        y += 12.0;
    }
}

fn radar_age(weather: Option<&Weather>) -> Option<f64> {
    weather.and_then(|wx| {
        match (
            wx.age_min(WeatherProduct::RegionalRadar),
            wx.age_min(WeatherProduct::NationalRadar),
        ) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        }
    })
}

fn advisory_age(weather: Option<&Weather>) -> Option<f64> {
    weather.and_then(|wx| {
        [
            WeatherProduct::Sigmet,
            WeatherProduct::Airmet,
            WeatherProduct::CentreAdvisory,
            WeatherProduct::FlightRestriction,
        ]
        .into_iter()
        .filter_map(|p| wx.age_min(p))
        .min_by(f64::total_cmp)
    })
}

/// Formats product age and colour (`WHITE` fresh, `AMBER` old, `GAUGE_RED` expired).
pub(super) fn age_badge(product: WeatherProduct, age: Option<f64>) -> (String, Rgba8) {
    let Some(minutes) = age else {
        return ("---".to_owned(), LABEL);
    };
    if !is_valid(product, minutes) {
        return ("EXP".to_owned(), GAUGE_RED);
    }
    let label = format!("{}m", minutes.round() as i64);
    let colour = if product.is_old(minutes) {
        AMBER
    } else {
        WHITE
    };
    (label, colour)
}
