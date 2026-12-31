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
        ground_speed_kt: Some(120.0),
        flight_path_pitch_deg: 2.0,
        flight_path_drift_deg: 3.0,
        is_reversion,
        active_leg_magenta,
        has_active_course: true,
        pathway_target_alt_ft: Some(5_000.0),
        cross_track_nm: Some(0.0),
        alt_ft: Some(4_900.0),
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
