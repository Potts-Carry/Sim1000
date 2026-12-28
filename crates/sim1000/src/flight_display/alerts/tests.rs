// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim1000_avionics::alerts::alerts;
use sim1000_avionics::flight_display::{FlightDisplay, Window};
use sim1000_avionics::utility::Words;

use super::*;
use crate::colours::CYAN;
use crate::seen::{instrument, texts};

fn came(number: usize, words: &str) -> Option<Came> {
    let words = Words::new(words).unwrap();
    Some(Came::Scheduled { number, words })
}

/// The number of the window among the scenes of the display: over all the others.
const SCENE: usize = 12;

/// [2: ANN-026, SYS-372]
#[test]
fn a_message_has_a_head_and_that_of_the_selected_one_is_black_on_white() {
    let window = AlertsWindow {
        messages: [
            came(2, "CALL HOME"),
            came(4, "SWITCH TANKS"),
            None,
            None,
            None,
        ],
        selected: 1,
    };
    let display = FlightDisplay {
        window: Some(Window::Alerts(window)),
        ..FlightDisplay::default()
    };
    let seen = instrument(&display, SCENE);
    let words = |colour| {
        let texts = texts(&seen, colour).into_iter();
        texts.map(|(word, _)| word).collect::<Vec<_>>()
    };
    assert_eq!(words(CYAN), ["Alerts"]);
    assert_eq!(words(BLACK), ["SCHEDULER 4"]);
    let white = ["SCHEDULER 2", "  - CALL HOME", "  - SWITCH TANKS"];
    assert_eq!(words(WHITE), white);
    let [upper, lower] = [(WHITE, "SCHEDULER 2"), (BLACK, "SCHEDULER 4")].map(|(colour, head)| {
        let mut texts = texts(&seen, colour).into_iter();
        texts.find(|(word, _)| word == head).unwrap().1
    });
    assert_eq!(upper, [LEFT, FIRST]);
    assert_eq!(lower, [LEFT, FIRST + PITCH]);
}

/// [2: ANN-279 normal]
#[test]
fn the_message_of_the_timer_says_what_the_guide_has() {
    let mut rows = alerts().unwrap().map(Result::unwrap);
    let row = rows.find(|alert| alert.row == "ANN-279").unwrap();
    assert_eq!([row.text, row.detail.unwrap()], TIMER);
    let crew = [1, 2, 3, 4].map(|number| came(number, "CALL"));
    let [one, two, three, four] = crew;
    let window = AlertsWindow {
        messages: [one, two, three, four, Some(Came::TimerExpired)],
        selected: 0,
    };
    let display = FlightDisplay {
        window: Some(Window::Alerts(window)),
        ..FlightDisplay::default()
    };
    let seen = texts(&instrument(&display, SCENE), WHITE);
    let at = |word: &str| seen.iter().find(|(is, _)| is == word).unwrap().1;
    // Under four of the crew it is still inside the window.
    let [left, y] = at("TIMER EXPIRD");
    assert_eq!([left, y], [LEFT, FIRST + 4.0 * PITCH]);
    assert!(y + SELECTED / 2.0 < FIELD.y + FIELD.h - EDGE_WIDTH);
    let [after, beside] = at("  - Timer has expired.");
    assert!(after > left && beside == y);
}
