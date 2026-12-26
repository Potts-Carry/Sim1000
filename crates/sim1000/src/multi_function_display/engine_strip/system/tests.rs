// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim_glass::Faces;
use sim1000_avionics::engine_strip::StripPage;

use super::super::tests::{crosses, figure, place, pointer, seen, tips, words};
use super::*;

/// The values of the right part of 02177-03b#fig-3-3.
fn system() -> EngineStrip {
    EngineStrip {
        page: StripPage::System,
        oil_pressure: pointer(72.6),
        oil_temperature: pointer(170.0),
        fuel_flow: pointer(1.0),
        totalizer: Some([11.0, 17.0]),
        ..figure()
    }
}

/// [2: EIS-012, EIS-013, EIS-016, EIS-017]
#[test]
fn the_page_has_its_values_in_figures_in_their_order() {
    let seen = seen(system());
    let order = [
        "RPM",
        "Oil PSI",
        "Oil °F",
        "Fuel Calc",
        "FFLOW GPH",
        "GAL Used",
        "GAL REM",
        "Fuel QTY GAL",
        "Electrical",
    ];
    let places = order.map(|word| place(&seen, word)[1]);
    assert!(places.is_sorted(), "{places:?}");
    for (label, figures) in [
        ("Oil PSI", "72.6"),
        ("Oil °F", "170"),
        ("FFLOW GPH", "1.0"),
        ("GAL Used", "11.0"),
        ("GAL REM", "17"),
    ] {
        let [left, right] = [label, figures].map(|word| place(&seen, word));
        assert!(
            (left[1] - right[1]).abs() < 0.1 && left[0] < right[0],
            "{label}"
        );
    }
    let words = words(&seen);
    for gone in ["Oil PRES", "Oil TEMP", "EGT", "ENG HRS"] {
        assert!(!words.iter().any(|word| word == gone), "{gone}");
    }
    // The head of the round gauge and a pointer for each tank, and no other.
    assert_eq!(tips(&seen).len(), 3);
    assert_eq!(crosses(&seen), 0);
}

/// [2: EIS-021 limit] [2: EIS-068]
#[test]
fn a_part_of_a_gallon_that_remains_is_left_out() {
    for (left, figures) in [(16.99, "16"), (17.0, "17"), (0.4, "0")] {
        let totalizer = Some([11.04, left]);
        let words = words(&seen(EngineStrip {
            totalizer,
            ..system()
        }));
        for wanted in [figures, "11.0"] {
            assert!(words.iter().any(|word| word == wanted), "{left}: {words:?}");
        }
    }
}

/// [2: EIS-005, EIS-070 invalid] [2: EIS-004 limit]
#[test]
fn what_is_not_known_is_crossed_out_and_what_flashes_is_dark() {
    let without_flow = EngineStrip {
        fuel_flow: Pointer::default(),
        totalizer: None,
        ..system()
    };
    assert_eq!(crosses(&seen(without_flow)), 3);
    let mut dark = system();
    dark.oil_pressure.is_dark = true;
    let seen = seen(dark);
    assert!(!words(&seen).iter().any(|word| word == "72.6"));
    assert_eq!(crosses(&seen), 0);
}

/// [2: EIS-012]
#[test]
fn the_longest_label_stays_clear_of_its_figures_and_of_the_cross() {
    let faces = Faces::load().unwrap();
    let width = |style: sim_glass::Text, text| faces.width(style.face, style.size, text).unwrap();
    let end = LEFT + width(LABEL, FLOW);
    let figures = ENDS[1] - width(FIGURES, "10.5");
    let field = ENDS[1] - WIDTH;
    assert!(figures - end > 3.0, "{end} {figures}");
    assert!(field - end > 3.0, "{end} {field}");
}
