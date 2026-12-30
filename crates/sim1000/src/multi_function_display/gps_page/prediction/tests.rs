// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::time::Duration;

use avionics_base::calendar::Date;
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::navigation_status::Ahead;
use sim1000_avionics::setup::TimeFormat;

use super::*;
use crate::multi_function_display::gps_page::tests::{line, page, told};
use crate::seen::{Seen, areas};

const ARRIVAL: Duration = Duration::from_secs(15 * 3_600 + 31 * 60);
const DAY: Date = Date {
    year: 2021,
    month: 2,
    day: 17,
};

/// As in the picture of the guide.
fn of() -> Prediction {
    Prediction {
        waypoint: End::Here,
        time: Some(ARRIVAL),
        date: Some(DAY),
        verdict: Verdict::Unknown,
        cursor: None,
        duplicates: None,
        way: Placed::Measured(Ahead::default()),
    }
}

fn shown(prediction: Prediction) -> Vec<Seen> {
    told(GpsPage {
        prediction: Some(prediction),
        ..page()
    })
}

/// The lines of the box from the top.
fn all(seen: &[Seen]) -> Vec<String> {
    let button = BUTTON[1];
    let lines = lines().into_iter().chain([button]);
    lines.map(|y| line(seen, SERVICES, y)).collect()
}

/// The words that are dark on the cursor, and how many grounds that has.
fn lit(seen: &[Seen]) -> (Vec<String>, usize) {
    let is_here = |at: &[f32; 2]| at[0] >= SERVICES.x && at[1] > SERVICES.y;
    let words = crate::seen::texts(seen, BLACK).into_iter();
    let words = words.filter(|(words, at)| is_here(at) && !words.is_empty());
    let grounds = areas(seen, CYAN).into_iter();
    let grounds = grounds.filter(|corners| corners.iter().all(is_here));
    (words.map(|(words, _)| words).collect(), grounds.count())
}

/// [2: SYS-131] [2: SYS-137]
#[test]
fn the_box_stands_in_the_place_of_the_services() {
    let seen = shown(of());
    let wanted = [
        "Waypoint P.POS",
        "ARV Time 15 : 31 UTC",
        "ARV Date 17 - FEB - 21",
        "Compute RAIM?",
    ];
    assert_eq!(all(&seen), wanted);
    assert_eq!(lit(&seen), (Vec::new(), 0));
    let titles = crate::seen::words(&seen, crate::colours::WHITE);
    let has = |title: &str| titles.iter().any(|(words, _)| words == title);
    assert!(has("RAIM Prediction") && !has("SBAS Selection"));
}

/// [2: SYS-131 invalid]
#[test]
fn what_is_not_known_has_lines() {
    let seen = shown(Prediction {
        waypoint: End::Unknown,
        time: None,
        date: None,
        ..of()
    });
    let wanted = [
        "Waypoint ______",
        "ARV Time __ : __ UTC",
        "ARV Date __ - ___ - __",
        "Compute RAIM?",
    ];
    assert_eq!(all(&seen), wanted);
}

/// [2: SYS-133] [2: SYS-134] [2: SYS-135] [2: SYS-136]
#[test]
fn the_button_says_what_came_of_it() {
    for (verdict, wanted) in [
        (Verdict::Runs, "Computing Availability"),
        (Verdict::Available, "RAIM Available"),
        (Verdict::Unavailable, "RAIM not Available"),
    ] {
        let seen = shown(Prediction { verdict, ..of() });
        assert_eq!(all(&seen)[3], wanted);
        // Its edge stays in the box.
        let edges = crate::seen::texts(&seen, WHITE);
        assert!(edges.iter().any(|(words, _)| words == wanted));
    }
}

/// The cursor lights a whole field, and of what is entered the part that the knob turns.
///
/// [2: SYS-131]
#[test]
fn the_cursor_lights_what_it_stands_on() {
    let with = |field, entry| {
        lit(&shown(Prediction {
            cursor: Some((field, entry)),
            ..of()
        }))
    };
    let words = |all: &[&str]| (all.iter().map(ToString::to_string).collect(), all.len());
    assert_eq!(with(Field::Waypoint, Entry::Nothing), words(&["P.POS"]));
    let time = words(&["15", ":", "31", "UTC"]);
    let sorted = |(mut words, grounds): (Vec<String>, usize)| {
        words.sort();
        (words, grounds)
    };
    assert_eq!(sorted(with(Field::Time, Entry::Nothing)), sorted(time));
    let minutes = with(Field::Time, Entry::Clock([7, 42], 1));
    assert_eq!(minutes, words(&["42"]));
    let hours = with(Field::Time, Entry::Clock([7, 42], 0));
    assert_eq!(hours, words(&["07"]));
    for (place, wanted) in [(0, "29"), (1, "MAR"), (2, "22")] {
        let day = Date {
            year: 2022,
            month: 3,
            day: 29,
        };
        assert_eq!(with(Field::Date, Entry::Day(day, place)), words(&[wanted]));
    }
    let button = with(Field::Compute, Entry::Nothing);
    assert_eq!(button, words(&["Compute RAIM?"]));
    // In the dark half of its flashing it lights nothing.
    let cursor = Some((Field::Compute, Entry::Nothing));
    let seen = told(GpsPage {
        prediction: Some(Prediction { cursor, ..of() }),
        is_dark: true,
        ..page()
    });
    assert_eq!(lit(&seen), (Vec::new(), 0));
}

/// [2: SYS-477]
#[test]
fn the_time_has_the_form_of_the_crew() {
    let seen = told(GpsPage {
        prediction: Some(of()),
        format: TimeFormat::LocalTwelve,
        ..page()
    });
    assert_eq!(all(&seen)[1], "ARV Time 03 : 31 PMLCL");
}
