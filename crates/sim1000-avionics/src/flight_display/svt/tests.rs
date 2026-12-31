// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Tests for SVT softkey gating, availability checks, and flight-path geometry.

use avionics_base::readings::Readings;
use avionics_base::time::{STEP, Time};

use super::*;
use crate::engine_strip::Counted;
use crate::softkeys::levels::{Look, Softkey};
use crate::unit::{Act, FlightUnit};

fn key_of(row: &crate::softkeys::levels::Row, label: &str) -> Option<Softkey> {
    row.iter().flatten().find(|key| key.label == label).copied()
}

fn step_pfd(unit: &mut FlightUnit, counted: &mut Counted, now: &mut Time, acts: &[Act]) {
    *now = now.after(STEP);
    unit.step(*now, &Readings::NONE, counted, acts.iter().copied())
        .unwrap();
}

#[test]
fn svt_012_terrain_gates_other_softkeys_and_preserves_state() {
    let mut prefs = SvtPrefs::default();
    assert_eq!(prefs.state(TERRAIN_KEY), Some(KeyState::Ready));
    assert_eq!(prefs.state(WIRE_KEY), Some(KeyState::Ready));
    assert_eq!(prefs.state(PATHWAYS_KEY), Some(KeyState::Unavailable));
    assert_eq!(prefs.state(HDG_LBL_KEY), Some(KeyState::Unavailable));
    assert_eq!(prefs.state(APT_SIGN_KEY), Some(KeyState::Unavailable));

    // Pressing gated keys with terrain off does nothing.
    assert!(prefs.press(PATHWAYS_KEY));
    assert!(prefs.press(HDG_LBL_KEY));
    assert!(prefs.press(APT_SIGN_KEY));
    assert!(!prefs.pathways && !prefs.heading_labels && !prefs.airport_signs);

    // Wire works independently.
    assert!(prefs.press(WIRE_KEY));
    assert!(prefs.wire);

    // Turning terrain on unlocks all three; toggling them on and terrain off preserves state.
    assert!(prefs.press(TERRAIN_KEY));
    assert!(prefs.press(PATHWAYS_KEY));
    assert!(prefs.press(HDG_LBL_KEY));
    assert!(prefs.press(APT_SIGN_KEY));
    assert_eq!(prefs.state(PATHWAYS_KEY), Some(KeyState::On));
    assert_eq!(prefs.state(HDG_LBL_KEY), Some(KeyState::On));
    assert_eq!(prefs.state(APT_SIGN_KEY), Some(KeyState::On));

    assert!(prefs.press(TERRAIN_KEY));
    assert_eq!(prefs.state(PATHWAYS_KEY), Some(KeyState::Unavailable));
    assert!(prefs.pathways && prefs.heading_labels && prefs.airport_signs);
}

#[test]
fn svt_008_009_availability_and_fpm_geometry() {
    let prefs = SvtPrefs {
        terrain: true,
        pathways: true,
        heading_labels: true,
        airport_signs: true,
        wire: false,
    };
    let good = SvtInputs {
        prefs,
        has_pitch: true,
        has_bank: true,
        heading_deg: Some(355.0),
        lat_deg: Some(39.0),
        track_deg: Some(5.0),
        ground_speed_kt: Some(120.0),
        vertical_speed_fpm: Some(600.0),
        has_active_course: true,
        airport_cue: Some(AirportCue {
            ident: *b"KILG",
            bearing_deg: 2.0,
            distance_nm: 7.5,
            elevation_ft: 80.0,
        }),
        ..SvtInputs::default()
    };
    let view = SvtView::from_inputs(good);
    assert!(view.active);
    assert!(view.shows_flight_path_marker());
    assert!(view.shows_pathways());
    assert!(view.shows_heading_labels());
    assert!(view.shows_airport_sign());
    assert!((view.flight_path_drift_deg - 10.0).abs() < 1e-6);
    assert!(view.flight_path_pitch_deg > 2.5 && view.flight_path_pitch_deg < 3.2);

    // Losing GPS or going past 89 deg latitude turns SVT off.
    assert!(
        !SvtView::from_inputs(SvtInputs {
            lat_deg: None,
            ..good
        })
        .active
    );
    assert!(
        !SvtView::from_inputs(SvtInputs {
            lat_deg: Some(89.5),
            ..good
        })
        .active
    );
    // Losing attitude or heading turns SVT off.
    assert!(
        !SvtView::from_inputs(SvtInputs {
            has_pitch: false,
            ..good
        })
        .active
    );
    assert!(
        !SvtView::from_inputs(SvtInputs {
            heading_deg: None,
            ..good
        })
        .active
    );
    // Slow ground speed hides flight path marker (SVT-020).
    let slow = SvtView::from_inputs(SvtInputs {
        ground_speed_kt: Some(25.0),
        ..good
    });
    assert!(slow.active);
    assert!(!slow.shows_flight_path_marker());
    // Loss of active course hides pathways (SVT-031).
    let no_course = SvtView::from_inputs(SvtInputs {
        has_active_course: false,
        ..good
    });
    assert!(!no_course.shows_pathways());
}

#[test]
fn airport_cue_visibility_and_ident_bands() {
    let cue = |d| AirportCue {
        ident: *b"KDOV",
        bearing_deg: 0.0,
        distance_nm: d,
        elevation_ft: 28.0,
    };
    assert!(!cue(4.4).is_visible());
    assert!(cue(4.5).is_visible() && cue(4.5).shows_ident());
    assert!(cue(8.0).is_visible() && cue(8.0).shows_ident());
    assert!(cue(8.1).is_visible() && !cue(8.1).shows_ident());
    assert!(cue(15.0).is_visible() && !cue(15.0).shows_ident());
    assert!(!cue(15.1).is_visible());
}

/// [2: SYS-180] [2: SYS-181] [2: SYS-182] [2: SYS-183]
#[test]
fn pfd_opt_svs_softkeys_wire_through_flight_unit_and_setup() {
    let mut now = Time::START.after(STEP);
    let mut unit = FlightUnit::new(now);
    let mut counted = Counted::default();
    step_pfd(&mut unit, &mut counted, &mut now, &[]);

    // Open PFD Opt -> SVS (check slot via label to avoid fragile slot assumptions).
    let find_slot = |unit: &FlightUnit, label: &str| {
        unit.shown()
            .softkeys
            .iter()
            .position(|k| k.is_some_and(|s| s.label == label))
            .map(|idx| (idx + 1) as u8)
            .unwrap()
    };
    let opt = find_slot(&unit, "PFD Opt");
    step_pfd(&mut unit, &mut counted, &mut now, &[Act::Softkey(opt)]);
    let svs = find_slot(&unit, "SVS");
    step_pfd(&mut unit, &mut counted, &mut now, &[Act::Softkey(svs)]);

    let row = &unit.shown().softkeys;
    assert_eq!(key_of(row, PATHWAYS_KEY).unwrap().look, Look::Subdued);
    assert_eq!(key_of(row, TERRAIN_KEY).unwrap().bar, Some(false));

    // Turn on Terrain (slot 2), then Pathways (slot 1), HDG LBL (slot 3), APT Sign (slot 4).
    step_pfd(&mut unit, &mut counted, &mut now, &[Act::Softkey(2)]);
    step_pfd(&mut unit, &mut counted, &mut now, &[Act::Softkey(1)]);
    step_pfd(&mut unit, &mut counted, &mut now, &[Act::Softkey(3)]);
    step_pfd(&mut unit, &mut counted, &mut now, &[Act::Softkey(4)]);

    let row = &unit.shown().softkeys;
    assert_eq!(key_of(row, TERRAIN_KEY).unwrap().bar, Some(true));
    assert_eq!(key_of(row, PATHWAYS_KEY).unwrap().bar, Some(true));
    assert_eq!(key_of(row, HDG_LBL_KEY).unwrap().bar, Some(true));
    assert_eq!(key_of(row, APT_SIGN_KEY).unwrap().bar, Some(true));
    assert!(counted.setup.map.svt.terrain);
    assert!(counted.setup.map.svt.pathways);
    assert!(counted.setup.map.svt.heading_labels);
    assert!(counted.setup.map.svt.airport_signs);
}

#[test]
fn conformal_fields_propagate_from_inputs() {
    let view = SvtView::from_inputs(SvtInputs {
        lat_deg: Some(39.0),
        lon_deg: Some(-75.5),
        heading_true_deg: Some(345.0),
        ..SvtInputs::default()
    });
    assert_eq!(view.lat_deg, Some(39.0));
    assert_eq!(view.lon_deg, Some(-75.5));
    assert_eq!(view.heading_true_deg, Some(345.0));
}
