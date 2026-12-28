// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim1000_avionics::flight_display::{Clocks, FlightDisplay, Window};
use sim1000_avionics::utility::{Button, Counts};

use super::*;
use crate::seen::{Seen, areas, instrument, texts, words};

/// The number of the lower right corner among the scenes of the display.
const SCENE: usize = 12;

/// The corner with a timer that has counted so many seconds.
fn told(seconds: u64, references: Option<ReferencesWindow>) -> Vec<Seen> {
    let display = FlightDisplay {
        clocks: Clocks {
            timer: GenericTimer {
                time: Duration::from_secs(seconds),
                counts: Counts::Down,
                button: Button::Stop,
            },
            ..Clocks::default()
        },
        window: references.map(Window::References),
        ..FlightDisplay::default()
    };
    instrument(&display, SCENE)
}

fn window(field: Field, entry: Option<Entry>) -> Vec<Seen> {
    told(
        3_723,
        Some(ReferencesWindow {
            field,
            entry,
            menu: None,
        }),
    )
}

fn has(seen: &[Seen], colour: Rgba8, word: &str) -> bool {
    texts(seen, colour).iter().any(|(its, _)| its == word)
}

/// [2: PFD-166 normal] [2: PFD-257]
#[test]
fn the_time_stands_at_the_foot_with_its_name() {
    for (seconds, written) in [
        (0, "0:00:00"),
        (75, "0:01:15"),
        (35_999, "9:59:59"),
        (36_000, "10:00:00"),
        (400_000, "99:59:59"),
    ] {
        let seen = told(seconds, None);
        let all = texts(&seen, WHITE);
        let [(name, at), (time, there)] = &all[..] else {
            panic!("{all:?}");
        };
        assert_eq!((name.as_str(), time.as_str()), ("TMR", written));
        assert_eq!((*at, *there), ([903.0, 701.5], [1_018.7, 700.7]));
    }
}

/// [2: PFD-257]
#[test]
fn at_an_unusual_attitude_and_under_a_window_it_does_not_stand_at_the_foot() {
    let unusual = FlightDisplay {
        is_unusual: true,
        ..FlightDisplay::default()
    };
    assert!(instrument(&unusual, SCENE).is_empty());
    assert!(!has(&window(Field::Knots(0), None), WHITE, "TMR"));
}

/// [2: PFD-165 normal]
#[test]
fn the_window_has_the_time_the_direction_and_the_button() {
    let seen = window(Field::Knots(0), None);
    assert!(has(&seen, LABEL, "Timer"));
    assert!(has(&seen, CYAN, "Dn"));
    assert!(has(&seen, WHITE, "Stop?"));
    let all = words(&seen, CYAN);
    let time = all.iter().find(|(word, _)| word == "01:02:03");
    assert!(time.is_some(), "{all:?}");
}

/// The letters that are black at the height of the line, one after the other.
fn dark(seen: &[Seen]) -> String {
    let all = texts(seen, BLACK).into_iter();
    all.filter(|(_, [_, y])| *y == LINE)
        .map(|(word, _)| word)
        .collect()
}

/// [2: PFD-165 normal]
#[test]
fn what_the_cursor_stands_on_is_black_on_cyan() {
    let entered = Some(Entry::Time([1, 2, 3, 4, 5, 6], 3));
    let up = Some(Entry::Counts(Counts::Up));
    for (field, entry, word, [left, right]) in [
        (Field::Time, None, "01:02:03", [788.0, 861.0]),
        (Field::Time, entered, "4", [823.0, 837.0]),
        (Field::Counts, None, "Dn", [874.0, 901.0]),
        (Field::Counts, up, "Up", [874.0, 901.0]),
        (Field::Button, None, "Stop?", [925.0, 985.0]),
        (Field::Knots(0), None, "", [0.0, 0.0]),
    ] {
        let seen = window(field, entry);
        assert_eq!(dark(&seen), word, "{field:?}");
        let grounds = areas(&seen, CYAN).into_iter().flatten();
        let here = grounds.filter(|[_, y]| (y - LINE).abs() < 11.0);
        let places: Vec<f32> = here.map(|[x, _]| x).collect();
        assert_eq!(places.is_empty(), word.is_empty());
        assert!(
            places.iter().all(|x| (left..=right).contains(x)),
            "{places:?}"
        );
    }
    // What is being entered stands in the place of what is there.
    assert!(!has(&window(Field::Counts, up), CYAN, "Dn"));
}
