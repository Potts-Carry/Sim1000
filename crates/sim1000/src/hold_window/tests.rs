// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Rendering tests for the PFD & MFD `Hold at` windows, `HOLD` row, and `ANN-181` message text.

use avionics_base::legs::Side;
use avionics_base::memory::Ident;
use sim_glass::Rect;
use sim1000_avionics::alerts_window::AlertsWindow;
use sim1000_avionics::faults::Faults;
use sim1000_avionics::flight_display::{FlightDisplay, Window};
use sim1000_avionics::hold_window::{HoldCursor, HoldWindow};
use sim1000_avionics::key_window::KeyWindow;
use sim1000_avionics::messages::{Came, MOST};
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::plan_work::PlanFault;
use sim1000_avionics::setup::{North, Units};
use sim1000_avionics::system_messages::{About, SystemMessage};

use crate::colours::{BLACK, CYAN, WHITE};
use crate::hold_window::TITLE;
use crate::seen::{Seen, areas, instrument, right, texts};

/// Index of the lower-right corner window scene on the flight display.
const PFD_SCENE: usize = 12;
/// Bounds of the PFD lower-right corner window (`corner::FIELD`).
const PFD_BOX: Rect = Rect::new(717.0, 490.0, 306.0, 221.0);

fn sample(is_activate: bool, cursor: HoldCursor) -> HoldWindow {
    HoldWindow {
        cursor,
        is_dark: false,
        side: "East",
        ident: Ident::new("KDOV").unwrap(),
        sign: None,
        course_deg: 90,
        is_outbound: false,
        is_distance: false,
        time_s: 60,
        distance_nm: 4.0,
        turn: Side::Right,
        efc_hhmm: None,
        is_activate,
        fault: None,
    }
}

fn both(window: HoldWindow, north: North) -> [Vec<Seen>; 2] {
    let units = Units {
        north,
        ..Units::default()
    };
    let flight = FlightDisplay {
        window: Some(Window::Hold(window)),
        units,
        ..FlightDisplay::default()
    };
    let multi_function = MultiFunctionDisplay {
        key: Some(KeyWindow::Hold(window)),
        units,
        ..MultiFunctionDisplay::default()
    };
    let without = right(&MultiFunctionDisplay::default()).len();
    let mut scenes = right(&multi_function);
    assert_eq!(scenes.len(), without.wrapping_add(1));
    [instrument(&flight, PFD_SCENE), scenes.pop().unwrap()]
}

fn joined(seen: &[Seen], colour: sim_glass::Rgba8) -> String {
    texts(seen, colour)
        .into_iter()
        .map(|(word, _)| word)
        .collect()
}

/// [2: FPL-150] [2: FPL-151] [2: FPL-152] [2: FPL-156] [2: FPL-157]
#[test]
fn pfd_and_mfd_render_hold_fields_header_preview_and_button() {
    for (is_activate, button) in [(false, "Load?"), (true, "Activate?")] {
        for seen in both(sample(is_activate, HoldCursor::Course), North::Magnetic) {
            let white = joined(&seen, WHITE);
            let cyan = joined(&seen, CYAN);
            let black = joined(&seen, BLACK);
            assert!(white.contains("KDOV"), "{white}");
            assert!(white.contains(button), "{white}");
            assert!(cyan.contains("Inbound"), "{cyan}");
            assert!(cyan.contains("Time"), "{cyan}");
            assert!(cyan.contains("1:00"), "{cyan}");
            assert!(cyan.contains("Right"), "{cyan}");
            assert!(cyan.contains("__:__"), "{cyan}");
            assert!(black.contains("090\u{b0}"), "{black}");
            let has_title = texts(&seen, CYAN).iter().any(|(w, _)| w == TITLE)
                || texts(&seen, WHITE).iter().any(|(w, _)| w == TITLE);
            assert!(has_title);
        }
    }
    // Distance mode + Outbound + Left + EFC populated.
    let dist_window = HoldWindow {
        is_outbound: true,
        is_distance: true,
        distance_nm: 6.5,
        turn: Side::Left,
        efc_hhmm: Some(1234),
        ..sample(true, HoldCursor::Button)
    };
    for seen in both(dist_window, North::True) {
        let cyan = joined(&seen, CYAN);
        assert!(cyan.contains("090\u{b0}T"), "{cyan}");
        assert!(cyan.contains("Outbound"), "{cyan}");
        assert!(cyan.contains("Distance"), "{cyan}");
        assert!(cyan.contains("6.5NM"), "{cyan}");
        assert!(cyan.contains("Left"), "{cyan}");
        assert!(cyan.contains("12:34"), "{cyan}");
        assert_eq!(joined(&seen, BLACK), "Activate?");
    }
}

/// [2: FPL-150]
#[test]
fn pfd_hold_popup_stays_inside_corner_and_clears_oat_isa_and_softkeys() {
    let seen = both(sample(false, HoldCursor::Course), North::Magnetic)[0].clone();
    let pfd_box = PFD_BOX;
    let oat_isa = Rect::new(0.0, 687.5, 200.0, 47.5);
    assert!(pfd_box.x >= oat_isa.right());
    assert!(pfd_box.bottom() <= 736.0);
    for poly in areas(&seen, CYAN) {
        for pt in poly {
            assert!(
                pt[0] >= pfd_box.x - 1.0 && pt[0] <= pfd_box.right() + 1.0,
                "pt={pt:?} outside {pfd_box:?}"
            );
            assert!(
                pt[1] >= pfd_box.y - 1.0 && pt[1] <= pfd_box.bottom() + 1.0,
                "pt={pt:?} outside {pfd_box:?}"
            );
        }
    }
}

/// [2: FPL-150]
#[test]
fn hold_window_renders_fault_overlay() {
    let window = HoldWindow {
        fault: Some(PlanFault::NoPosition),
        ..sample(true, HoldCursor::Button)
    };
    for seen in both(window, North::Magnetic) {
        let white = joined(&seen, WHITE);
        assert!(white.contains("NO GPS POSITION"), "{white}");
    }
}

/// [2: FPL-160] [2: ANN-181]
#[test]
fn hold_expired_alert_uses_exact_manual_text() {
    let mut messages = [None; MOST];
    messages[0] = Some(Came::System(SystemMessage {
        about: About::HoldExpired,
        waypoint: None,
        localizer: None,
    }));
    let flight = FlightDisplay {
        window: Some(Window::Alerts(AlertsWindow {
            messages,
            faults: Faults::NONE,
            above: 0,
            selected: 0,
        })),
        ..FlightDisplay::default()
    };
    let seen = instrument(&flight, PFD_SCENE);
    let black = joined(&seen, BLACK);
    let white = texts(&seen, WHITE)
        .into_iter()
        .map(|(word, _)| word)
        .collect::<Vec<_>>()
        .join(" ");
    assert!(black.contains("HOLD EXPIRED"), "{black}");
    assert!(white.contains("Holding EFC time expired."), "{white}");
}
