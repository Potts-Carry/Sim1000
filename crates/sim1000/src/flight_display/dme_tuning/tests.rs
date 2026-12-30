// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Drawing tests for the DME tuning window.

use sim1000_avionics::bearings::dme::DmeWindow;
use sim1000_avionics::flight_display::{FlightDisplay, Window};
use sim1000_avionics::setup::Follows;

use crate::colours::{BLACK, CYAN, WHITE};
use crate::seen::{Seen, instrument, texts};

fn shown(window: DmeWindow) -> Vec<Seen> {
    let display = FlightDisplay {
        window: Some(Window::Dme(window)),
        ..FlightDisplay::default()
    };
    instrument(&display, 12)
}

#[test]
fn closed_list_shows_active_mode_highlighted() {
    let seen = shown(DmeWindow {
        mode: Follows::First,
        list: None,
    });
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
    let seen = shown(DmeWindow {
        mode: Follows::First,
        list: Some(Follows::Second),
    });
    let cyan = texts(&seen, CYAN);
    let white = texts(&seen, WHITE);
    let black = texts(&seen, BLACK);
    assert!(black.iter().any(|(w, _)| w == "NAV2"), "{black:?}");
    assert!(cyan.iter().any(|(w, _)| w == "NAV2"), "{cyan:?}");
    assert!(white.iter().any(|(w, _)| w == "NAV1"), "{white:?}");
    assert!(white.iter().any(|(w, _)| w == "HOLD"), "{white:?}");
}
