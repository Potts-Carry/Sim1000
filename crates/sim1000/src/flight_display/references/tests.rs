// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim1000_avionics::flight_display::{FlightDisplay, Settings, Window};

use super::*;
use crate::colours::WHITE;
use crate::seen::{Seen, areas, instrument, texts, words};

/// The number of the window among the scenes of the display: over all the others.
const SCENE: usize = 12;

const fn set(knots: u16, is_on: bool) -> Reference {
    Reference { knots, is_on }
}

/// The window with the second speed changed and the third one off.
fn told(cursor: Field) -> Vec<Seen> {
    let display = FlightDisplay {
        settings: Settings {
            speeds: [set(68, true), set(57, true), set(62, false), set(74, true)],
            ..Settings::default()
        },
        window: Some(Window::References(ReferencesWindow {
            field: cursor,
            entry: None,
            menu: None,
        })),
        ..FlightDisplay::default()
    };
    instrument(&display, SCENE)
}

/// The words of a colour at about this height.
fn at(seen: &[Seen], colour: Rgba8, y: f32) -> Vec<String> {
    let all = words(seen, colour).into_iter();
    let here = all.filter(|(_, [_, there])| (there - y).abs() < 4.0);
    here.map(|(word, _)| word).collect()
}

/// [2: PFD-027 normal] [2: PFD-028 normal] [2: PFD-253]
#[test]
fn each_speed_has_its_name_its_figures_and_its_switch() {
    let seen = told(Field::Knots(0));
    assert!(
        texts(&seen, CYAN)
            .iter()
            .any(|(word, _)| word == "References")
    );
    let lines = [
        ("GLIDE", None, "On"),
        ("VR", Some("57"), "On"),
        ("Vx", Some("62"), "Off"),
        ("Vy", Some("74"), "On"),
    ];
    let mut y = 556.0;
    for (name, figures, switch) in lines {
        assert_eq!(at(&seen, WHITE, y).first().map(String::as_str), Some(name));
        let cyan = at(&seen, CYAN, y);
        assert_eq!(
            cyan.iter().any(|word| Some(word.as_str()) == figures),
            figures.is_some()
        );
        assert!(cyan.iter().any(|word| word == switch), "{cyan:?}");
        y += 21.0;
    }
}

/// [2: PFD-027 normal]
#[test]
fn a_speed_that_is_not_as_at_first_has_a_star() {
    let seen = told(Field::Knots(0));
    let all = texts(&seen, WHITE).into_iter();
    let stars: Vec<_> = all.filter(|(word, _)| word == "*").collect();
    assert_eq!(stars, [("*".to_owned(), [921.0, 577.0])]);
    // One knot is enough, up or down.
    for (knots, has_star) in [(54, true), (55, false), (56, true)] {
        let display = FlightDisplay {
            settings: Settings {
                speeds: [
                    set(68, true),
                    set(knots, true),
                    set(62, true),
                    set(74, true),
                ],
                ..Settings::default()
            },
            window: Some(Window::References(ReferencesWindow {
                field: Field::Knots(0),
                entry: None,
                menu: None,
            })),
            ..FlightDisplay::default()
        };
        let seen = instrument(&display, SCENE);
        let stars = texts(&seen, WHITE);
        let has = stars.iter().any(|(word, _)| word == "*");
        assert_eq!(has, has_star, "{knots}");
    }
}

/// [2: PFD-253]
#[test]
fn what_the_cursor_stands_on_is_black_on_cyan() {
    for (cursor, word, y, [left, right]) in [
        (Field::Knots(0), "68", 556.0, [870.0, 916.0]),
        (Field::Knots(3), "74", 619.0, [870.0, 916.0]),
        (Field::Switch(1), "On", 577.0, [960.0, 1_000.0]),
        (Field::Switch(2), "Off", 598.0, [960.0, 1_000.0]),
    ] {
        let seen = told(cursor);
        let black = words(&seen, BLACK);
        assert!(
            black
                .iter()
                .any(|(is, [_, there])| is == word && *there == y),
            "{black:?}"
        );
        assert!(black.iter().all(|(_, [_, there])| (there - y).abs() < 4.0));
        let grounds = areas(&seen, CYAN);
        let [ground] = &grounds[..] else {
            panic!("{grounds:?}");
        };
        assert!(
            ground
                .iter()
                .all(|[x, there]| (left..=right).contains(x) && (there - y).abs() < 10.0)
        );
    }
}

/// [2: PFD-028 normal]
#[test]
fn the_green_arrow_points_to_where_the_switch_can_be_turned() {
    let seen = told(Field::Knots(0));
    let tips = |colour| -> Vec<_> {
        let all = areas(&seen, colour).into_iter();
        let tips = all.map(|corners| corners[1]);
        // Below the speeds is the line of the minimum altitude.
        tips.filter(|[_, y]| *y < 630.0).collect()
    };
    let [off, on] = [950.0, 1_010.0];
    assert_eq!(
        tips(GREEN),
        [[off, 556.0], [off, 577.0], [on, 598.0], [off, 619.0]]
    );
    assert_eq!(
        tips(DARK),
        [[on, 556.0], [on, 577.0], [off, 598.0], [on, 619.0]]
    );
}
