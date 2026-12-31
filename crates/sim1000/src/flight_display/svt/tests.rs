// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Render tests for Synthetic Vision (SVT) backdrop, overlays, tape masking, and reversion FOV.

use sim1000_avionics::flight_display::FlightDisplay;
use sim1000_avionics::flight_display::svt::{AirportCue, SvtPrefs, SvtView};
use sim1000_avionics::map::Layers;

use super::*;
use crate::FlightFace;

fn level_display() -> FlightDisplay {
    crate::seen::attitude(2.0, 0.0, 0.0)
}

fn active_svt(is_reversion: bool, active_leg_magenta: bool) -> SvtView {
    SvtView {
        prefs: SvtPrefs {
            terrain: true,
            pathways: true,
            heading_labels: true,
            airport_signs: true,
            wire: false,
        },
        active: true,
        heading_deg: Some(360.0),
        lat_deg: Some(40.0),
        lon_deg: Some(-75.0),
        heading_true_deg: Some(350.0),
        ground_speed_kt: Some(120.0),
        flight_path_pitch_deg: 2.0,
        flight_path_drift_deg: 3.0,
        is_reversion,
        active_leg_magenta,
        has_active_course: true,
        pathway_target_alt_ft: Some(5_000.0),
        cross_track_nm: Some(0.0),
        alt_ft: Some(4_900.0),
        geo_alt_ft: None,
        airport_cue: Some(AirportCue {
            ident: *b"KILG",
            bearing_deg: 8.0,
            distance_nm: 6.5,
            elevation_ft: 80.0,
        }),
    }
}

#[test]
fn svt_frame_differs_from_plain_attitude_and_respects_inactive_state() {
    let mut face = FlightFace::new().unwrap();
    let plain = level_display();
    let with_svt = FlightDisplay {
        over_ground: sim1000_avionics::flight_display::OverGround {
            svt: active_svt(false, true),
            ..plain.over_ground
        },
        ..plain
    };
    let inactive_svt = FlightDisplay {
        over_ground: sim1000_avionics::flight_display::OverGround {
            svt: SvtView {
                active: false,
                ..active_svt(false, true)
            },
            ..plain.over_ground
        },
        ..plain
    };
    let plain_frame = face.frame(&plain, &Layers::NONE).unwrap();
    let svt_frame = face.frame(&with_svt, &Layers::NONE).unwrap();
    let off_frame = face.frame(&inactive_svt, &Layers::NONE).unwrap();
    assert_ne!(plain_frame, svt_frame);
    assert_eq!(plain_frame, off_frame);
}

#[test]
fn svt_reversion_and_localizer_green_pathway_render_differently() {
    let mut face = FlightFace::new().unwrap();
    let base = level_display();
    let with = |svt| FlightDisplay {
        over_ground: sim1000_avionics::flight_display::OverGround {
            svt,
            ..base.over_ground
        },
        ..base
    };
    let gps = with(active_svt(false, true));
    let loc = with(active_svt(false, false));
    let rev = with(active_svt(true, true));
    let gps_f = face.frame(&gps, &Layers::NONE).unwrap();
    let loc_f = face.frame(&loc, &Layers::NONE).unwrap();
    let rev_f = face.frame(&rev, &Layers::NONE).unwrap();
    assert_ne!(gps_f, loc_f);
    assert_ne!(gps_f, rev_f);
}

#[test]
fn overlaps_tape_excludes_airspeed_and_altitude_columns() {
    // Airspeed tape spans x=154.5..240.5, altitude tape spans x=703.5..808.5.
    assert!(overlaps_tape(200.0, 4.0));
    assert!(overlaps_tape(750.0, 4.0));
    assert!(!overlaps_tape(460.0, 16.0));
    assert!(!overlaps_tape(80.0, 10.0));
    assert!(!overlaps_tape(920.0, 10.0));
}

struct RidgeDb(f64);

impl avionics_base::navdata::NavDb for RidgeDb {
    fn terrain_ft(
        &self,
        at: avionics_base::earth::LatLon,
    ) -> Result<Option<f64>, avionics_base::navdata::NavDbError> {
        let north_nm = (at.lat_deg - 40.0) * 60.0;
        let elev = if north_nm > 2.0 { self.0 } else { 500.0 };
        Ok(Some(elev))
    }
}

#[test]
fn svt_dem_relief_differs_from_fallback_and_shades_caution_and_warning() {
    let mut face = FlightFace::new().unwrap();
    let base = level_display();
    let display = FlightDisplay {
        over_ground: sim1000_avionics::flight_display::OverGround {
            svt: active_svt(false, true),
            ..base.over_ground
        },
        ..base
    };
    let origin = avionics_base::earth::LatLon::new(40.0, -75.0);
    let mut low = Layers::NONE;
    low.terrain.sample_from(origin, &RidgeDb(2_000.0));
    let mut caution = Layers::NONE;
    caution.terrain.sample_from(origin, &RidgeDb(4_200.0));
    let mut warning = Layers::NONE;
    warning.terrain.sample_from(origin, &RidgeDb(5_200.0));

    let f_fallback = face.frame(&display, &Layers::NONE).unwrap();
    let f_low = face.frame(&display, &low).unwrap();
    let f_caution = face.frame(&display, &caution).unwrap();
    let f_warning = face.frame(&display, &warning).unwrap();
    let colours_of = |frame: &sim_glass::UnitFrame| -> Vec<Rgba8> {
        frame
            .sheets
            .iter()
            .flat_map(|s| s.scenes.iter())
            .flat_map(|sc| crate::seen::scene(&sc.scene))
            .map(|item| item.colour)
            .collect()
    };
    let low_c = colours_of(&f_low);
    let caution_c = colours_of(&f_caution);
    let warning_c = colours_of(&f_warning);
    assert_ne!(f_fallback, f_low);
    assert!(!low_c.contains(&RELIEF_CAUTION) && !low_c.contains(&RELIEF_WARNING));
    assert!(caution_c.contains(&RELIEF_CAUTION) && !caution_c.contains(&RELIEF_WARNING));
    assert!(warning_c.contains(&RELIEF_WARNING));
}

#[test]
fn conformal_view_emits_and_gates_on_required_inputs() {
    let mut base = level_display();
    base.over_ground.svt = active_svt(false, true);
    let view = ground(&base).expect("valid conformal SVT view");
    assert_eq!(view.id, VIEW_ID);
    assert_eq!(view.rect, SCREEN);
    match view.content {
        MapContent::Conformal(c) => {
            assert_eq!(c.lat_deg, 40.0);
            assert_eq!(c.lon_deg, -75.0);
            assert!((c.height_msl_m - 4_900.0 * METRES_PER_FOOT).abs() < 1e-6);
            assert_eq!(c.heading_true_deg, 350.0);
            assert_eq!(c.pitch_deg, 2.0);
            assert_eq!(c.bank_deg, 0.0);
            assert!((c.pixels_per_degree - f64::from(attitude::EYE).to_radians()).abs() < 1e-9);
            assert_eq!(c.boresight, [f64::from(NOSE.x), f64::from(NOSE.y)]);
        }
        other => panic!("expected Conformal view, got {other:?}"),
    }

    let mut inactive = base;
    inactive.over_ground.svt.active = false;
    assert!(ground(&inactive).is_none());

    for notice in [AttitudeNotice::StandStill, AttitudeNotice::WingsLevel] {
        let mut noticed = base;
        noticed.attitude_notice = Some(notice);
        assert!(ground(&noticed).is_none());
    }

    let mut low = base;
    low.over_ground.svt.alt_ft = Some(-1_400.0);
    assert!(ground(&low).is_none());

    let mut missing_gps = base;
    missing_gps.over_ground.svt.lon_deg = None;
    assert!(ground(&missing_gps).is_none());

    let mut bad_hdg = base;
    bad_hdg.over_ground.svt.heading_true_deg = Some(f64::NAN);
    assert!(ground(&bad_hdg).is_none());

    // Geometric GPS MSL altitude overrides barometric altitude for conformal camera height.
    let mut with_geo = base;
    with_geo.over_ground.svt.geo_alt_ft = Some(5_150.0);
    match ground(&with_geo).expect("geo altitude view").content {
        MapContent::Conformal(c) => {
            assert!((c.height_msl_m - 5_150.0 * METRES_PER_FOOT).abs() < 1e-6);
        }
        other => panic!("expected Conformal view, got {other:?}"),
    }

    // Non-finite geometric altitude falls back cleanly to barometric altitude.
    let mut nan_geo = base;
    nan_geo.over_ground.svt.geo_alt_ft = Some(f64::NAN);
    match ground(&nan_geo)
        .expect("baro fallback view when geo_alt_ft is NaN")
        .content
    {
        MapContent::Conformal(c) => {
            assert!((c.height_msl_m - 4_900.0 * METRES_PER_FOOT).abs() < 1e-6);
        }
        other => panic!("expected Conformal view, got {other:?}"),
    }
}

#[test]
fn conformal_svt_uses_isotropic_scale_and_wider_angle_window() {
    assert!((f64::from(CONFORMAL_PX_PER_DEG) - f64::from(attitude::EYE).to_radians()).abs() < 1e-5);
    let mut display = level_display();
    let mut svt = active_svt(false, true);
    svt.airport_cue = Some(AirportCue {
        ident: *b"KOFF",
        bearing_deg: 308.0,
        distance_nm: 6.5,
        elevation_ft: 100.0,
    });
    svt.prefs.pathways = false;
    svt.prefs.heading_labels = false;
    display.over_ground.svt = svt;

    let mut stylized = FlightFace::new().unwrap();
    let stylized_frame = stylized.frame(&display, &Layers::NONE).unwrap();
    let mut conformal = FlightFace::new().unwrap();
    conformal.set_host_terrain(true);
    let conformal_frame = conformal.frame(&display, &Layers::NONE).unwrap();

    let has_koff = |frame: &sim_glass::UnitFrame| {
        frame.sheets.iter().any(|sheet| {
            sheet.scenes.iter().any(|slot| {
                crate::seen::scene(&slot.scene).into_iter().any(
                    |item| matches!(&item.shape, crate::seen::Shape::Text(t, ..) if t == "KOFF"),
                )
            })
        })
    };
    assert!(!has_koff(&stylized_frame));
    assert!(has_koff(&conformal_frame));
}

#[test]
fn host_terrain_opens_background_and_skips_stylized_backdrop() {
    let mut display = level_display();
    display.over_ground.svt = active_svt(false, true);

    let mut local_face = FlightFace::new().unwrap();
    let local_frame = local_face.frame(&display, &Layers::NONE).unwrap();

    let mut host_face = FlightFace::new().unwrap();
    host_face.set_host_terrain(true);
    let host_frame = host_face.frame(&display, &Layers::NONE).unwrap();

    assert_eq!(local_frame.sheets[0].maps.len(), 1);
    assert_eq!(host_frame.sheets[0].maps.len(), 1);
    assert_eq!(host_frame.sheets[0].maps[0].id, VIEW_ID);

    // Local backdrop fills SCREEN; host SVT leaves zero-area borders around the SCREEN opening.
    let area_of = |items: &[crate::seen::Seen]| -> f32 {
        items
            .iter()
            .filter_map(|item| match &item.shape {
                crate::seen::Shape::Area(pts) if pts.len() >= 3 => {
                    let min_x = pts.iter().map(|p| p[0]).fold(f32::INFINITY, f32::min);
                    let max_x = pts.iter().map(|p| p[0]).fold(f32::NEG_INFINITY, f32::max);
                    let min_y = pts.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
                    let max_y = pts.iter().map(|p| p[1]).fold(f32::NEG_INFINITY, f32::max);
                    Some((max_x - min_x) * (max_y - min_y))
                }
                _ => None,
            })
            .sum()
    };
    let local_ground = crate::seen::scene(&local_frame.sheets[0].scenes[0].scene);
    let host_ground = crate::seen::scene(&host_frame.sheets[0].scenes[0].scene);
    assert!(area_of(&local_ground) > 100_000.0);
    assert_eq!(area_of(&host_ground), 0.0);

    // Local attitude scene fills the deepest stylized terrain band; host SVT omits it.
    let [_, _, _, (_, deepest_col)] = TERRAIN_BANDS;
    let local_att = crate::seen::scene(&local_frame.sheets[0].scenes[1].scene);
    let host_att = crate::seen::scene(&host_frame.sheets[0].scenes[1].scene);
    assert!(local_att.iter().any(|s| s.colour == deepest_col));
    assert!(!host_att.iter().any(|s| s.colour == deepest_col));
    assert!(host_att.iter().any(|s| s.colour == WHITE));

    // Extreme pitch still falls back to stylized backdrop even with host terrain enabled.
    let mut steep = crate::seen::attitude(85.0, 0.0, 0.0);
    steep.over_ground.svt = active_svt(false, true);
    let steep_frame = host_face.frame(&steep, &Layers::NONE).unwrap();
    let steep_ground = crate::seen::scene(&steep_frame.sheets[0].scenes[0].scene);
    assert!(area_of(&steep_ground) > 100_000.0);
}
