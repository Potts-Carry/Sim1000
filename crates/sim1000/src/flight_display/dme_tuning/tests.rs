// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Drawing tests for the ADF/DME tuning window.

use sim1000_avionics::bearings::adf::{AdfMode, AdfWindow, TITLE_ALONE, TITLE_BOTH, TuningField};
use sim1000_avionics::bearings::dme::{DmeWindow, TITLE};
use sim1000_avionics::flight_display::{FlightDisplay, Window};
use sim1000_avionics::setup::Follows;

use crate::colours::{BLACK, CYAN, GREEN, WHITE};
use crate::seen::{Seen, instrument, texts};

fn shown(window: DmeWindow) -> Vec<Seen> {
    let display = FlightDisplay {
        window: Some(Window::Dme(window)),
        ..FlightDisplay::default()
    };
    instrument(&display, 12)
}

fn dme_only(mode: Follows, list: Option<Follows>) -> DmeWindow {
    DmeWindow {
        title: TITLE,
        has_dme: true,
        mode,
        list,
        adf: None,
        focus: TuningField::DmeMode,
        cursor_on: true,
    }
}

#[test]
fn closed_list_shows_active_mode_highlighted() {
    let seen = shown(dme_only(Follows::First, None));
    let cyan = texts(&seen, CYAN);
    let white = texts(&seen, WHITE);
    let black = texts(&seen, BLACK);
    assert!(cyan.iter().any(|(w, _)| w == "DME Tuning"), "{cyan:?}");
    assert!(white.iter().any(|(w, _)| w == "DME"), "{white:?}");
    assert!(white.iter().any(|(w, _)| w == "Mode"), "{white:?}");
    assert!(black.iter().any(|(w, _)| w == "NAV1"), "{black:?}");
    assert!(!white.iter().any(|(w, _)| w == "HOLD"), "{white:?}");
}

#[test]
fn open_list_shows_all_three_choices_with_selection_in_cyan() {
    let seen = shown(dme_only(Follows::First, Some(Follows::Second)));
    let cyan = texts(&seen, CYAN);
    let white = texts(&seen, WHITE);
    let black = texts(&seen, BLACK);
    assert!(black.iter().any(|(w, _)| w == "NAV2"), "{black:?}");
    assert!(cyan.iter().any(|(w, _)| w == "NAV2"), "{cyan:?}");
    assert!(white.iter().any(|(w, _)| w == "NAV1"), "{white:?}");
    assert!(white.iter().any(|(w, _)| w == "HOLD"), "{white:?}");
}

#[test]
fn adf_only_window_shows_frequencies_mode_and_volume() {
    let seen = shown(DmeWindow {
        title: TITLE_ALONE,
        has_dme: false,
        mode: Follows::First,
        list: None,
        adf: Some(AdfWindow {
            active_khz: Some(350),
            standby_khz: 190,
            mode: AdfMode::AdfBfo,
            volume_pct: 65,
            edit_digit: None,
            draft_khz: None,
        }),
        focus: TuningField::Standby,
        cursor_on: true,
    });
    let cyan = texts(&seen, CYAN);
    let green = texts(&seen, GREEN);
    let white = texts(&seen, WHITE);
    let black = texts(&seen, BLACK);
    assert!(cyan.iter().any(|(w, _)| w == "ADF Tuning"), "{cyan:?}");
    assert!(green.iter().any(|(w, _)| w == "350.0"), "{green:?}");
    assert!(black.iter().any(|(w, _)| w == "0190.0"), "{black:?}");
    assert!(white.iter().any(|(w, _)| w == "ADF/BFO"), "{white:?}");
    assert!(white.iter().any(|(w, _)| w == "65%"), "{white:?}");
    assert!(!white.iter().any(|(w, _)| w == "DME"), "{white:?}");
}

#[test]
fn adf_dme_combined_window_shows_both_sections() {
    let seen = shown(DmeWindow {
        title: TITLE_BOTH,
        has_dme: true,
        mode: Follows::Second,
        list: Some(Follows::Hold),
        adf: Some(AdfWindow {
            active_khz: None,
            standby_khz: 410,
            mode: AdfMode::Adf,
            volume_pct: 50,
            edit_digit: None,
            draft_khz: None,
        }),
        focus: TuningField::DmeMode,
        cursor_on: true,
    });
    let cyan = texts(&seen, CYAN);
    let green = texts(&seen, GREEN);
    let white = texts(&seen, WHITE);
    assert!(cyan.iter().any(|(w, _)| w == "ADF/DME Tuning"), "{cyan:?}");
    assert!(green.iter().any(|(w, _)| w == "____._"), "{green:?}");
    assert!(white.iter().any(|(w, _)| w == "DME"), "{white:?}");
    assert!(cyan.iter().any(|(w, _)| w == "HOLD"), "{cyan:?}");
}
