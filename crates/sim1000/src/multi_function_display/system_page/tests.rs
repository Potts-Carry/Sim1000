// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::memory::Name;
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::system_page::{DATABASE_LINES, Owner, Page};

use super::*;
use crate::seen::{Seen, lines, right, texts};

fn unit(name: &'static str, works: bool) -> Option<ShownUnit> {
    Some(ShownUnit { name, works })
}

fn says(label: &'static str, words: &str, is_out: bool) -> Option<DatabaseLine> {
    let words = (!words.is_empty()).then(|| Name::new(words).unwrap());
    Some(DatabaseLine::Says(label, Shown { words, is_out }))
}

fn page() -> SystemPage {
    let mut page = SystemPage {
        units: [None; LINES],
        units_of: [0, 17],
        owner: Owner::MultiFunction,
        databases: [None; DATABASE_LINES],
        databases_of: [0, 6],
        cursor: None,
        is_dark: false,
    };
    page.units[..3].copy_from_slice(&[unit("COM1", true), unit("COM2", false), unit("EAU1", true)]);
    page.databases[..6].copy_from_slice(&[
        Some(DatabaseLine::Head("Navigation - INTERNAL")),
        says("Region", "K1", false),
        says("Effective", "04-OCT-24", false),
        says("Expires", "01-NOV-24", true),
        Some(DatabaseLine::Head("Terrain - INTERNAL")),
        says("Region", "", false),
    ]);
    page
}

/// What the page shows. It lies over the edges of the display.
fn told(page: SystemPage) -> Vec<Seen> {
    told_with(false, page)
}

fn told_with(has_checklists: bool, page: SystemPage) -> Vec<Seen> {
    let scenes = right(&MultiFunctionDisplay {
        system: Some(Page::System(page)),
        has_checklists,
        ..MultiFunctionDisplay::default()
    });
    assert_eq!(scenes.len(), 7);
    scenes[6].clone()
}

/// The words of any colour on the line at `y` between these ends, from the left.
fn line(seen: &[Seen], y: f32, [from, to]: [f32; 2]) -> String {
    let mut all: Vec<_> = [WHITE, LABEL, AMBER, BLACK]
        .into_iter()
        .flat_map(|colour| texts(seen, colour))
        .filter(|(_, at)| (from..to).contains(&at[0]) && (at[1] - y).abs() < 1.0)
        .collect();
    all.sort_by(|(_, a), (_, b)| a[0].total_cmp(&b[0]));
    let words: Vec<_> = all.into_iter().map(|(word, _)| word).collect();
    words.join(" ")
}

const LEFT: [f32; 2] = [UNITS.x, UNITS.x + UNITS.w];
const RIGHT: [f32; 2] = [FRAME.x, FRAME.x + FRAME.w];

/// [2: SYS-094] [2: DBM-027]
#[test]
fn each_unit_has_its_mark_and_dashes_for_what_it_does_not_tell() {
    let seen = told(page());
    assert_eq!(line(&seen, UNITS.y, LEFT), "LRU Information");
    let heads = "Status Serial Number Version";
    assert_eq!(line(&seen, HEADS_Y, LEFT), heads);
    for (number, name) in ["COM1", "COM2", "EAU1"].into_iter().enumerate() {
        let y = FIRST_UNIT + UNIT_PITCH * number as f32;
        let dashes = format!("{name} {NO_SERIAL} {NO_VERSION}");
        assert_eq!(line(&seen, y, LEFT), dashes);
    }
    let near = |colour| -> Vec<f32> {
        let strokes = lines(&seen, colour, 2.5).into_iter();
        strokes
            .map(|[a, b]| ((a[1] + b[1]) / 2.0 - FIRST_UNIT) / UNIT_PITCH)
            .map(f32::round)
            .collect()
    };
    assert_eq!(near(GREEN), [0.0, 0.0, 2.0, 2.0]);
    assert_eq!(near(GAUGE_RED), [1.0, 1.0]);
}

/// [2: SYS-095] [2: WXR-015]
#[test]
fn the_airframe_has_a_line_for_each_thing() {
    let seen = told(page());
    let version = env!("CARGO_PKG_VERSION");
    let all = [
        "Airframe 172S".into(),
        format!("SYS Software Version {version}"),
        format!("Configuration ID {NOTHING}"),
        format!("CRG Part Number {NOTHING}"),
        format!("System ID {NOTHING}"),
        "Checklist Not Available".into(),
    ];
    assert_eq!(line(&seen, FRAME.y, RIGHT), "Airframe");
    for (number, said) in all.into_iter().enumerate() {
        let y = FIRST_OF_FRAME + PITCH * number as f32;
        assert_eq!(line(&seen, y, RIGHT), said);
    }
}

/// [2: SYS-095]
#[test]
fn with_checklists_nothing_says_that_there_are_none() {
    let seen = told_with(true, page());
    let y = FIRST_OF_FRAME + PITCH * 5.0;
    assert_eq!(line(&seen, y, RIGHT), format!("Checklist {NOTHING}"));
    let above = line(&seen, y - PITCH, RIGHT);
    assert_eq!(above, format!("System ID {NOTHING}"));
}

/// [2: DBM-011]
#[test]
fn a_day_that_is_out_is_amber_and_a_line_parts_the_databases() {
    let seen = told(page());
    assert_eq!(line(&seen, DATABASES.y, RIGHT), "MFD1 Database");
    for (number, said) in [
        "Navigation - INTERNAL",
        "Region K1",
        "Effective 04-OCT-24",
        "Expires 01-NOV-24",
        "Terrain - INTERNAL",
        "Region _______",
    ]
    .into_iter()
    .enumerate()
    {
        let y = FIRST_OF_DATABASES + PITCH * number as f32;
        assert_eq!(line(&seen, y, RIGHT), said);
    }
    let amber = texts(&seen, AMBER);
    assert_eq!(amber.len(), 1);
    assert_eq!(amber[0].0, "01-NOV-24");
    let parts = lines(&seen, WHITE, 1.0);
    let [[a, b]] = parts[..] else {
        panic!("{parts:?}")
    };
    assert_eq!([a[1], b[1]], [FIRST_OF_DATABASES + PITCH * 3.5; 2]);
}

/// [2: SYS-097] [2: SYS-098] [2: SYS-099]
#[test]
fn the_line_under_the_cursor_is_dark_on_light() {
    let with = |cursor, is_dark, units_of| {
        let seen = told(SystemPage {
            cursor,
            is_dark,
            units_of,
            ..page()
        });
        let dark = texts(&seen, BLACK).into_iter();
        dark.map(|(word, _)| word).collect::<Vec<_>>()
    };
    let none: [&str; 0] = [];
    assert_eq!(with(None, false, [0, 17]), none);
    assert_eq!(with(Some(Cursor::Unit(2)), false, [0, 17]), ["EAU1"]);
    assert_eq!(with(Some(Cursor::Unit(2)), false, [1, 17]), ["COM2"]);
    assert_eq!(with(Some(Cursor::Unit(2)), true, [0, 17]), none);
    let frame = with(Some(Cursor::Airframe(5)), false, [0, 17]);
    assert_eq!(frame, ["Checklist"]);
    let database = with(Some(Cursor::Database(3)), false, [0, 17]);
    assert_eq!(database, ["Expires"]);
}
