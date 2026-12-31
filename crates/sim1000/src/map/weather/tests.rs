// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Tests for FIS-B weather overlay rendering, expiration gating, and flight categories.

use avionics_base::earth::LatLon;
use avionics_weather::{
    Advisory, AdvisoryKind, AirmetKind, Metar, Observed, RadarLoop, Weather, WeatherGrid,
    WeatherProduct,
};
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::map::{Detail, Layers, Map, MapRange, Orientation, Room, Subject};
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::weather::WeatherBadge;

use sim_glass::Rect;

use super::legend::age_badge;
use super::*;
use crate::MultiFunctionFace;
use crate::colours::{AMBER, GAUGE_RED, LABEL, WHITE};

const HOME: LatLon = LatLon {
    lat_deg: 39.0,
    lon_deg: -75.5,
};

fn base_map(room: Room, weather: WeatherBadge) -> Map {
    Map {
        room,
        subject: Subject::Aircraft,
        range: MapRange::SMALLEST.turned(6),
        detail: Detail::All,
        orientation: Orientation::North,
        up_deg: 0.0,
        at: Placed::Measured(Some(HOME)),
        nose_deg: Some(0.0),
        east_deg: Some(-10.0),
        weather,
        ..Map::default()
    }
}

fn sample_metar(
    ident: &str,
    ceiling_ft: Option<f64>,
    visibility_sm: Option<f64>,
    age: f64,
) -> Metar {
    Metar {
        ident: ident.to_owned(),
        at: LatLon {
            lat_deg: HOME.lat_deg + 0.08,
            lon_deg: HOME.lon_deg - 0.12,
        },
        text: "METAR TEST".to_owned(),
        ceiling_ft,
        visibility_sm,
        wind_deg: Some(270.0),
        wind_kt: 10.0,
        gust_kt: None,
        altimeter_inhg: Some(29.92),
        temperature_c: Some(15.0),
        dewpoint_c: Some(10.0),
        age_min: age,
    }
}

fn sample_advisories() -> Vec<Advisory> {
    vec![
        Advisory {
            kind: AdvisoryKind::Sigmet,
            text: "CONVECTIVE SIGMET".to_owned(),
            outline: vec![
                LatLon {
                    lat_deg: HOME.lat_deg + 0.02,
                    lon_deg: HOME.lon_deg + 0.02,
                },
                LatLon {
                    lat_deg: HOME.lat_deg + 0.22,
                    lon_deg: HOME.lon_deg + 0.04,
                },
                LatLon {
                    lat_deg: HOME.lat_deg + 0.18,
                    lon_deg: HOME.lon_deg + 0.24,
                },
            ],
            height_ft: None,
            age_min: 8.0,
        },
        Advisory {
            kind: AdvisoryKind::Airmet(AirmetKind::FreezingLevel),
            text: "FRZ LVL 12000".to_owned(),
            outline: vec![
                LatLon {
                    lat_deg: HOME.lat_deg - 0.2,
                    lon_deg: HOME.lon_deg - 0.25,
                },
                LatLon {
                    lat_deg: HOME.lat_deg - 0.1,
                    lon_deg: HOME.lon_deg + 0.25,
                },
            ],
            height_ft: Some(12_000.0),
            age_min: 15.0,
        },
    ]
}

fn sample_weather() -> Weather {
    let national = WeatherGrid {
        south_west: LatLon {
            lat_deg: HOME.lat_deg - 0.25,
            lon_deg: HOME.lon_deg - 0.25,
        },
        cell_lon_deg: 0.15,
        cell_lat_deg: 0.15,
        columns: 3,
        levels: vec![0, 2, 5, 1, 6, 7, WeatherGrid::NOT_COVERED, 3, 4],
        age_min: 10.0,
    };
    let regional = WeatherGrid {
        south_west: LatLon {
            lat_deg: HOME.lat_deg - 0.25,
            lon_deg: HOME.lon_deg - 0.25,
        },
        cell_lon_deg: 0.15,
        cell_lat_deg: 0.15,
        columns: 3,
        levels: vec![0, WeatherGrid::NOT_COVERED, 0, 0, 7, 0, 0, 0, 0],
        age_min: 4.0,
    };
    let tops = WeatherGrid {
        south_west: LatLon {
            lat_deg: HOME.lat_deg - 0.2,
            lon_deg: HOME.lon_deg - 0.2,
        },
        cell_lon_deg: 0.2,
        cell_lat_deg: 0.2,
        columns: 2,
        levels: vec![30, 50, 70, 90],
        age_min: 12.0,
    };
    let metars = vec![
        sample_metar("KILG", Some(4500.0), Some(10.0), 12.0),
        sample_metar("KDOV", Some(2000.0), Some(4.0), 14.0),
        sample_metar("KACY", Some(700.0), Some(2.0), 20.0),
        sample_metar("KMIV", Some(200.0), Some(0.5), 25.0),
    ];
    let lightning = Observed {
        of: vec![LatLon {
            lat_deg: HOME.lat_deg + 0.05,
            lon_deg: HOME.lon_deg + 0.08,
        }],
        age_min: 3.0,
    };
    Weather {
        metars,
        advisories: sample_advisories(),
        regional: RadarLoop {
            newest: Some(regional),
            before: Vec::new(),
        },
        national: RadarLoop {
            newest: Some(national),
            before: Vec::new(),
        },
        cloud_tops: Some(tops),
        lightning,
        ..Weather::default()
    }
}

#[test]
fn age_badge_marks_fresh_old_and_expired_products() {
    let (missing, missing_col) = age_badge(WeatherProduct::RegionalRadar, None);
    assert_eq!(missing, "---");
    assert_eq!(missing_col, LABEL);

    let (fresh, fresh_col) = age_badge(WeatherProduct::RegionalRadar, Some(4.0));
    assert_eq!(fresh, "4m");
    assert_eq!(fresh_col, WHITE);

    let (old, old_col) = age_badge(WeatherProduct::RegionalRadar, Some(45.0));
    assert_eq!(old, "45m");
    assert_eq!(old_col, AMBER);

    let (exp, exp_col) = age_badge(WeatherProduct::RegionalRadar, Some(90.0));
    assert_eq!(exp, "EXP");
    assert_eq!(exp_col, GAUGE_RED);
}

#[test]
fn metar_colours_follow_manual_categories() {
    assert_eq!(
        metar_colour(&sample_metar("VFR", Some(4000.0), Some(10.0), 5.0)),
        VFR
    );
    assert_eq!(
        metar_colour(&sample_metar("MVFR", Some(2500.0), Some(6.0), 5.0)),
        MVFR
    );
    assert_eq!(
        metar_colour(&sample_metar("IFR", Some(800.0), Some(6.0), 5.0)),
        IFR
    );
    assert_eq!(
        metar_colour(&sample_metar("LIFR", Some(300.0), Some(6.0), 5.0)),
        LIFR
    );
    assert_eq!(
        metar_colour(&sample_metar("UNK", None, None, 5.0)),
        UNKNOWN_CAT
    );
}

#[test]
fn weather_layer_renders_with_and_without_data_and_hides_expired_or_detail_one() {
    let mut face = MultiFunctionFace::new().unwrap();
    let badge = WeatherBadge {
        is_weather_page: true,
        ..WeatherBadge::default()
    };
    let shown = MultiFunctionDisplay {
        map: Some(base_map(Room::Whole, badge)),
        ..MultiFunctionDisplay::default()
    };
    let wx = sample_weather();
    let with_wx = face
        .frame_with_weather(&shown, &Layers::NONE, Some(&wx))
        .unwrap();
    let without_wx = face.frame(&shown, &Layers::NONE).unwrap();
    assert_ne!(with_wx, without_wx);

    // Expired radar and METAR must not add map symbols on the Navigation Map.
    let mut expired = Weather::default();
    expired.regional.newest = Some(WeatherGrid {
        south_west: HOME,
        cell_lon_deg: 0.2,
        cell_lat_deg: 0.2,
        columns: 1,
        levels: vec![6],
        age_min: 120.0,
    });
    expired
        .metars
        .push(sample_metar("KEXP", Some(4000.0), Some(10.0), 600.0));
    let nav_badge = WeatherBadge {
        nexrad: true,
        metar: true,
        wx_legend: false,
        ..WeatherBadge::default()
    };
    let nav = MultiFunctionDisplay {
        map: Some(base_map(Room::Whole, nav_badge)),
        ..MultiFunctionDisplay::default()
    };
    let expired_frame = face
        .frame_with_weather(&nav, &Layers::NONE, Some(&expired))
        .unwrap();
    let empty_frame = face
        .frame_with_weather(&nav, &Layers::NONE, Some(&Weather::default()))
        .unwrap();
    assert_eq!(expired_frame, empty_frame);

    // Detail 1 hides weather overlays on Navigation Map (MAP-196).
    let d1_nav = MultiFunctionDisplay {
        map: Some(Map {
            detail: Detail::One,
            ..base_map(Room::Whole, nav_badge)
        }),
        ..MultiFunctionDisplay::default()
    };
    let d1_with = face
        .frame_with_weather(&d1_nav, &Layers::NONE, Some(&wx))
        .unwrap();
    let d1_empty = face
        .frame_with_weather(&d1_nav, &Layers::NONE, Some(&Weather::default()))
        .unwrap();
    assert_eq!(d1_with, d1_empty);
}

#[test]
fn legend_rect_covers_whole_and_inset_and_omits_compass() {
    let win = Rect::new(0.0, 0.0, 872.0, 682.0);
    let on = WeatherBadge {
        wx_legend: true,
        nexrad: true,
        ..WeatherBadge::default()
    };
    assert!(legend_rect(win, &base_map(Room::Whole, on)).is_some());
    assert!(legend_rect(win, &base_map(Room::Inset, on)).is_some());
    assert!(legend_rect(win, &base_map(Room::Compass, on)).is_none());
    assert!(legend_rect(win, &base_map(Room::Whole, WeatherBadge::default())).is_none());
}

#[test]
fn weather_page_renders_empty_notice_distinct_from_live_data() {
    let mut face = MultiFunctionFace::new().unwrap();
    let badge = WeatherBadge {
        is_weather_page: true,
        ..WeatherBadge::default()
    };
    let shown = MultiFunctionDisplay {
        map: Some(base_map(Room::Whole, badge)),
        ..MultiFunctionDisplay::default()
    };
    let wx = sample_weather();
    let live = face
        .frame_with_weather(&shown, &Layers::NONE, Some(&wx))
        .unwrap();
    let empty = face
        .frame_with_weather(&shown, &Layers::NONE, Some(&Weather::default()))
        .unwrap();
    let absent = face.frame(&shown, &Layers::NONE).unwrap();
    let words_of = |frame: &sim_glass::UnitFrame| -> Vec<String> {
        frame
            .sheets
            .iter()
            .flat_map(|s| s.scenes.iter())
            .flat_map(|sc| crate::seen::scene(&sc.scene))
            .filter_map(|item| match item.shape {
                crate::seen::Shape::Text(text, _, _, _) => Some(text),
                _ => None,
            })
            .collect()
    };
    let live_words = words_of(&live);
    let empty_words = words_of(&empty);
    let absent_words = words_of(&absent);
    assert_ne!(live, empty);
    assert!(!live_words.iter().any(|w| w == "NO FIS-B WX DATA"));
    assert!(empty_words.iter().any(|w| w == "NO FIS-B WX DATA"));
    assert!(empty_words.iter().any(|w| w == "NO DATA"));
    assert!(absent_words.iter().any(|w| w == "NO FIS-B WX DATA"));
    assert!(absent_words.iter().any(|w| w == "NO DATA"));
}
