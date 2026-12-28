// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::setup::Setup;
use sim1000_avionics::setup_page::Cursor;

use super::*;
use crate::seen::{Seen, areas, right, texts};

const PAGE: SetupPage = SetupPage {
    part: Part::First,
    setup: Setup {
        units: sim1000_avionics::setup::Units {
            temperature: TemperatureUnit::Celsius,
            position: PositionFormat::Minutes,
        },
    },
    variation: Some(2.4),
    cursor: None,
    restores: None,
};

/// What the page shows, and what stands over it.
fn told(page: SetupPage) -> Vec<Vec<Seen>> {
    let scenes = right(&MultiFunctionDisplay {
        setup: Some(page),
        ..MultiFunctionDisplay::default()
    });
    scenes[6..].to_vec()
}

/// Everything in the line of this number of a box, from the left, and which of it can be changed.
fn line(seen: &[Seen], whole: &Box, number: u8) -> (String, String) {
    let left = left_of(whole);
    let y = whole.ends[0] + FIRST + PITCH * f32::from(number);
    let of = |colours: &[_]| {
        let all = colours.iter().flat_map(|colour| texts(seen, *colour));
        let mut all: Vec<_> = all
            .filter(|(_, at)| (left..left + WIDE).contains(&at[0]) && (at[1] - y).abs() < 3.0)
            .collect();
        all.sort_by(|(_, a), (_, b)| a[0].total_cmp(&b[0]));
        all.into_iter().map(|(word, _)| word).collect::<String>()
    };
    (of(&[LABEL, WHITE, CYAN, BLACK]), of(&[CYAN]))
}

/// [2: SYS-340, SYS-345, SYS-348]
#[test]
fn each_line_has_its_label_and_its_value_and_only_what_can_be_changed_is_cyan() {
    let seen = told(PAGE).remove(0);
    let units = [
        ("NAV AngleMagnetic(°)", ""),
        ("MAG VAR2°E", ""),
        ("DIS, SPDNautical(NM,KT)", ""),
        ("ALT, VSFeet(FT,FPM)", ""),
        ("TemperatureCelsius(°C)", "Celsius(°C)"),
        ("FuelGallons(GAL,GAL/HR)", ""),
        ("WeightPounds(LB)", ""),
        ("PositionHDDD°MM.MM'", "HDDD°MM.MM'"),
    ];
    for (number, (all, cyan)) in (0..).zip(units) {
        assert_eq!(line(&seen, &UNITS, number), (all.into(), cyan.into()));
    }
    for (whole, number, all) in [
        (&FLIGHT_DIRECTOR, 0, "Format ActiveSingle Cue"),
        (&DATA_BAR, 0, "Field 1GS"),
        (&DATA_BAR, 1, "Field 2DTK"),
        (&DATA_BAR, 2, "Field 3TRK"),
        (&DATA_BAR, 3, "Field 4ETE"),
        (&COM, 0, "Channel Spacing25.0 kHz"),
    ] {
        assert_eq!(line(&seen, whole, number), (all.into(), String::new()));
    }
    let names: Vec<_> = texts(&seen, WHITE)
        .into_iter()
        .map(|(word, _)| word)
        .collect();
    for whole in [&UNITS, &FLIGHT_DIRECTOR, &DATA_BAR, &COM] {
        assert!(names.contains(&whole.name.to_owned()), "{}", whole.name);
    }
}

#[test]
fn the_variation_has_its_side_and_lines_while_it_is_not_known() {
    for (variation, said) in [
        (Some(-4.6), "MAG VAR5°W"),
        (Some(-0.2), "MAG VAR0°E"),
        (None, "MAG VAR__°_"),
    ] {
        let seen = told(SetupPage { variation, ..PAGE }).remove(0);
        assert_eq!(line(&seen, &UNITS, 1).0, said);
    }
}

#[test]
fn the_field_at_the_cursor_is_dark_on_cyan_while_it_is_bright() {
    let with = |is_dark| {
        let mut page = PAGE;
        page.setup.units.temperature = TemperatureUnit::Fahrenheit;
        page.setup.units.position = PositionFormat::Seconds;
        let field = Field::Temperature;
        page.cursor = Some(Cursor { field, is_dark });
        told(page).remove(0)
    };
    let seen = with(false);
    let dark: String = texts(&seen, BLACK)
        .into_iter()
        .map(|(word, _)| word)
        .collect();
    assert_eq!(
        (dark.as_str(), areas(&seen, CYAN).len()),
        ("Fahrenheit(°F)", 1)
    );
    let seen = with(true);
    assert!(texts(&seen, BLACK).is_empty() && areas(&seen, CYAN).is_empty());
    assert_eq!(line(&seen, &UNITS, 4).1, "Fahrenheit(°F)");
    assert_eq!(line(&seen, &UNITS, 7).1, "HDDD°MM'SS.S\"");
}

/// [2: SYS-310]
#[test]
fn it_asks_before_it_goes_back_and_the_second_page_is_empty() {
    for (part, first) in [
        (Part::First, "Restore Setup 1"),
        (Part::Second, "Restore Setup 2"),
    ] {
        for (is_yes, lit) in [(true, "OK"), (false, "Cancel")] {
            let scenes = told(SetupPage {
                part,
                restores: Some(is_yes),
                ..PAGE
            });
            let [page, question] = scenes.try_into().expect("a page and a question");
            assert_eq!(texts(&page, WHITE).is_empty(), part == Part::Second);
            let words = texts(&question, WHITE).into_iter().map(|(word, _)| word);
            assert_eq!(words.collect::<Vec<_>>(), [first, "Page Defaults?"]);
            let highlighted = texts(&question, BLACK);
            assert_eq!(highlighted[0].0, lit);
        }
    }
}
