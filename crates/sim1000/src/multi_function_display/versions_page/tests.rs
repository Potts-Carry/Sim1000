// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::memory::Name;
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::system_page::{About, Page, Shown};

use super::*;
use crate::colours::BLACK;
use crate::seen::{Seen, lines, right, texts};

fn copy(number: &str, day: &str, is_out: bool) -> Option<Aboard> {
    Some(Aboard {
        number: Name::new(number).unwrap(),
        day: Name::new(day).unwrap(),
        is_out,
    })
}

/// The first database is out of its time, the third has no end, and the last is good.
fn page() -> VersionsPage {
    let mut active = [None; LISTED.len()];
    active[0] = copy("2101", "25-FEB-21", true);
    active[2] = copy("3.00", "N/A", false);
    active[7] = copy("2102", "25-MAR-21", false);
    VersionsPage {
        state: State::Out,
        active,
        cursor: None,
        is_dark: false,
        details: None,
    }
}

/// What the page shows. It lies over the edges of the display.
fn told(page: VersionsPage) -> Vec<Seen> {
    let scenes = right(&MultiFunctionDisplay {
        system: Some(Page::Versions(page)),
        ..MultiFunctionDisplay::default()
    });
    assert_eq!(scenes.len(), 7);
    scenes[6].clone()
}

/// The words of this colour whose middle or beginning is at `x`, and how high they stand.
fn at(seen: &[Seen], colour: Rgba8, x: f32) -> Vec<(String, f32)> {
    let all = texts(seen, colour).into_iter();
    all.filter(|(_, at)| (at[0] - x).abs() < 1.0)
        .map(|(words, at)| (words, at[1]))
        .collect()
}

fn words(all: Vec<(String, f32)>) -> Vec<String> {
    all.into_iter().map(|(words, _)| words).collect()
}

/// [2: DBM-041] [2: DBM-061] [2: DBM-086]
#[test]
fn a_copy_has_its_number_over_its_day_and_that_is_amber_when_it_is_over() {
    let seen = told(page());
    let [(standby, standby_x), (active, active_x)] = HEADS;
    assert_eq!(words(at(&seen, LABEL, standby_x)), [standby]);
    assert_eq!(words(at(&seen, LABEL, active_x)), [active]);
    assert_eq!(words(at(&seen, AMBER, active_x)), ["25-FEB-21"]);
    let white = at(&seen, WHITE, active_x);
    let find = |words: &str| {
        let mut all = white.iter();
        all.find(|(said, _)| said == words).unwrap().1
    };
    assert_eq!(find("2101"), FIRST_LINE - NUMBER_UP);
    assert_eq!(find("N/A") - find("3.00"), NUMBER_UP - DAY_UP);
    assert_eq!(find("2102"), FIRST_LINE + 7.0 * PITCH - NUMBER_UP);
    let none = white.iter().filter(|(said, _)| said == NOT_AVAILABLE);
    assert_eq!(none.count(), 5);
    assert_eq!(words(at(&seen, WHITE, standby_x)), [NOT_AVAILABLE; 8]);
}

/// [2: DBM-086]
#[test]
fn each_database_has_a_line_with_its_name() {
    let seen = told(page());
    let [name_x, up] = NAME;
    let names = at(&seen, LABEL, name_x);
    let mut expected = Vec::new();
    for (place, about) in LISTED.into_iter().enumerate() {
        let y = FIRST_LINE + PITCH * place as f32;
        expected.push((about.name().to_string(), y - up));
        assert!(y < LIST.y + LIST.h, "{about:?}");
    }
    assert_eq!(names, expected);
    let [from, to] = LINE;
    let rules: Vec<f32> = lines(&seen, WHITE, 1.0)
        .into_iter()
        .filter(|[a, b]| (a[0], b[0]) == (from, to))
        .map(|[a, _]| a[1])
        .collect();
    assert_eq!(
        rules,
        expected.iter().map(|(_, y)| y + up).collect::<Vec<_>>()
    );
}

/// [2: DBM-058] [2: DBM-086]
#[test]
fn the_state_stands_above_the_list() {
    for (state, said, colour) in [
        (State::Out, "Database Out of Date", AMBER),
        (State::Good, "OK", WHITE),
        (State::None, NOT_AVAILABLE, WHITE),
    ] {
        let seen = told(VersionsPage { state, ..page() });
        let above = at(&seen, colour, SAYS_X);
        assert_eq!(above[0], (said.to_string(), STATUS_Y));
        let below = at(&seen, WHITE, SAYS_X);
        let last = below.last().unwrap();
        assert_eq!(*last, ("No update in progress".to_string(), UPDATE_Y));
        assert_eq!(
            words(at(&seen, LABEL, LABEL_X)),
            ["Databases", "Database Update"]
        );
    }
}

/// [2: DBM-057]
#[test]
fn the_name_at_the_cursor_flashes() {
    let with = |cursor, is_dark| {
        let seen = told(VersionsPage {
            cursor,
            is_dark,
            ..page()
        });
        words(at(&seen, BLACK, NAME[0]))
    };
    assert_eq!(with(None, false), [""; 0]);
    assert_eq!(with(Some(3), false), ["Obstacle"]);
    assert_eq!(with(Some(3), true), [""; 0]);
}

/// [2: DBM-057] [2: DBM-086]
#[test]
fn the_window_has_a_line_for_each_thing_that_is_told() {
    let shown = |words: Option<&str>, is_out| Shown {
        words: words.map(|words| Name::new(words).unwrap()),
        is_out,
    };
    let details = Details {
        about: About::Navigation,
        lines: [
            ("Region", shown(Some("Everywhere"), false)),
            ("Cycle", shown(Some("2101"), false)),
            ("Effective", shown(None, false)),
            ("Expires", shown(Some("25-FEB-2021"), true)),
        ],
    };
    let seen = told(VersionsPage {
        details: Some(details),
        ..page()
    });
    let labels = at(&seen, LABEL, WINDOW.x + 20.0);
    assert_eq!(words(labels), ["Region", "Cycle", "Effective", "Expires"]);
    let mut values: Vec<_> = texts(&seen, WHITE);
    values.retain(|(_, at)| (WINDOW_FIRST..WINDOW.y + WINDOW.h).contains(&at[1]));
    for words in ["Everywhere", "2101", NOTHING] {
        assert!(values.iter().any(|(said, _)| said == words), "{words}");
    }
    let amber = texts(&seen, AMBER);
    let end = amber.iter().find(|(said, _)| said == "25-FEB-2021");
    assert_eq!(end.unwrap().1[1], WINDOW_FIRST + 3.0 * WINDOW_PITCH);
}
