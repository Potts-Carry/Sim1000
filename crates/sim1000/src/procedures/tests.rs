// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::memory::{Ident, Name};
use avionics_base::navdata::{ApproachGuidance, ProcedureKind};
use sim1000_avionics::flight_display::{FlightDisplay, Window};
use sim1000_avionics::key_window::KeyWindow;
use sim1000_avionics::menu::{Menu, MenuOption};
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::plan_work::PlanFault;
use sim1000_avionics::procedures::{LoadedProcedure, TITLE};

use super::*;
use crate::colours::WHITE;
use crate::seen::{Seen, instrument, right, texts};

/// The number of the window among the scenes of the flight display.
const SCENE: usize = 12;

const LABELS: [&str; 6] = [
    "Activate Vector-to-Final",
    "Activate Approach",
    "Activate Missed Approach",
    "Select Approach",
    "Select Arrival",
    "Select Departure",
];

fn loaded(kind: ProcedureKind, airport: &str, [title, transition]: [&str; 2]) -> LoadedProcedure {
    LoadedProcedure {
        airport: Ident::new(airport).unwrap(),
        key: Name::new("KEY").unwrap(),
        title: Name::new(title).unwrap(),
        kind,
        guidance: ApproachGuidance::Lpv,
        transition: Name::new(transition).ok(),
        runway: (kind != ProcedureKind::Arrival).then(|| Ident::new("01").unwrap()),
        is_changed: false,
    }
}

/// The window of 02177-03b#fig-5-74, with made-up names.
pub(crate) fn window() -> ProceduresWindow {
    let options = LABELS.map(|label| MenuOption {
        label,
        is_available: label.starts_with("Select"),
    });
    ProceduresWindow {
        options: Menu::new(options, Some(3)),
        loaded: [
            None,
            Some(loaded(ProcedureKind::Arrival, "KBBB", ["INTO3", "FAR"])),
            Some(loaded(ProcedureKind::Departure, "KAAA", ["AWAY4", "AWAYS"])),
        ],
        over: None,
    }
}

/// What each display shows of it.
pub(crate) fn both(window: ProceduresWindow) -> [Vec<Seen>; 2] {
    let flight = FlightDisplay {
        window: Some(Window::Procedures(window)),
        ..FlightDisplay::default()
    };
    let multi_function = MultiFunctionDisplay {
        key: Some(KeyWindow::Procedures(window)),
        ..MultiFunctionDisplay::default()
    };
    let without = right(&MultiFunctionDisplay::default()).len();
    let mut scenes = right(&multi_function);
    let over = scenes.split_off(without).into_iter().flatten().collect();
    [instrument(&flight, SCENE), over]
}

fn words(seen: &[Seen], colour: sim_glass::Rgba8) -> Vec<String> {
    texts(seen, colour)
        .into_iter()
        .map(|(word, _)| word)
        .collect()
}

/// [2: PRC-016] [2: PRC-018]
#[test]
fn an_option_that_cannot_be_used_is_subdued() {
    for seen in both(window()) {
        assert_eq!(words(&seen, IDLE), LABELS[..3]);
        assert_eq!(words(&seen, BLACK), ["Select Approach"]);
        let mut there = words(&seen, CYAN);
        there.retain(|word| word != TITLE);
        assert_eq!(there, LABELS[4..]);
    }
}

#[test]
fn what_is_asked_or_said_stands_over_the_window() {
    let asked = |over| {
        both(ProceduresWindow {
            over: Some(over),
            ..window()
        })
    };
    for seen in asked(Over::Discontinue { is_yes: false }) {
        let white = words(&seen, WHITE);
        assert!(
            white.iter().any(|word| word.contains("discontinue")),
            "{white:?}"
        );
        assert!(words(&seen, BLACK).contains(&"No".to_owned()));
        assert!(words(&seen, CYAN).contains(&"Yes".to_owned()));
    }
    for seen in asked(Over::Modified) {
        let words = words(&seen, WHITE);
        assert!(words.contains(&"Flight Plan Modified By Other User".to_owned()));
    }
    for seen in asked(Over::Fault(PlanFault::NoPosition)) {
        assert!(words(&seen, WHITE).contains(&"NO GPS POSITION".to_owned()));
    }
}
