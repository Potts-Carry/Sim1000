// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::utility::{Begins, Utility};

use super::*;
use crate::seen::{Seen, right, texts};

fn page() -> UtilityPage {
    UtilityPage {
        flight: (Begins::PowerOn, std::time::Duration::from_secs(3_725)),
        departure: (Begins::InAir, Some(72_239.0)),
        odometer: 44.64,
        trip: 12.0,
        average: Some(125.44),
        maximum: 140.1,
        ..Utility::default().page(None)
    }
}

/// What the page shows. It lies over the edges of the display.
fn told(page: UtilityPage) -> Vec<Seen> {
    let scenes = right(&MultiFunctionDisplay {
        utility: Some(page),
        ..MultiFunctionDisplay::default()
    });
    assert_eq!(scenes.len(), 7);
    scenes[6].clone()
}

/// Everything on the line at `y` in the boxes on the left, from the left.
fn line(seen: &[Seen], y: f32) -> String {
    let mut all: Vec<_> = [WHITE, CYAN, BLACK, LABEL]
        .into_iter()
        .flat_map(|colour| texts(seen, colour))
        .filter(|(_, at)| at[0] < BOX_X + BOX_WIDTH && (at[1] - y).abs() < 2.5)
        .collect();
    all.sort_by(|(_, a), (_, b)| a[0].total_cmp(&b[0]));
    all.into_iter().map(|(word, _)| word + " ").collect()
}

/// [2: SYS-353, SYS-354, SYS-357, SYS-436]
#[test]
fn each_line_has_its_label_and_its_value() {
    let seen = told(page());
    for (y, said) in [
        (FIRST_TIMER, "Generic Up Start? 0 0 : 0 0 : 0 0 "),
        (FIRST_TIMER + PITCH, "Flight Pwr-On 0 1 : 0 2 : 0 5 "),
        (
            FIRST_TIMER + PITCH * 2.0,
            "Departure Time In-Air 20:03 UTC ",
        ),
        (FIRST_OF_TRIP, "Odometer 44.6 NM "),
        (FIRST_OF_TRIP + PITCH, "Trip Odometer 12.0 NM "),
        (FIRST_OF_TRIP + PITCH * 2.0, "Trip Average GS 125.4 KT "),
        (FIRST_OF_TRIP + PITCH * 3.0, "Maximum GS 140.1 KT "),
        (TIMERS[0], "Timers "),
        (TRIP[0], "Trip Statistics "),
    ] {
        assert_eq!(line(&seen, y), said);
    }
}

/// [2: ADD-233, SYS-445]
#[test]
fn the_logger_says_whether_it_writes() {
    for (is_logging, status) in [(true, "Status Logging Data "), (false, "Status No Card ")] {
        let seen = told(UtilityPage {
            is_logging,
            ..page()
        });
        assert_eq!(line(&seen, LOGGER[0]), "Flight Data Logger ");
        assert_eq!(line(&seen, STATUS), status);
    }
}

/// [2: SYS-439 invalid]
#[test]
fn what_is_not_known_has_dashes() {
    let seen = told(Utility::default().page(None));
    let departure = line(&seen, FIRST_TIMER + PITCH * 2.0);
    assert_eq!(departure, "Departure Time Pwr-On __:__ UTC ");
    let average = line(&seen, FIRST_OF_TRIP + PITCH * 2.0);
    assert_eq!(average, "Trip Average GS ____ KT ");
}

/// [2: SYS-044, SYS-045]
#[test]
fn the_cursor_is_dark_on_cyan_and_stands_on_one_figure_of_an_entry() {
    let with = |field, entry, is_dark| {
        let cursor = Cursor {
            field,
            entry,
            is_dark,
        };
        let seen = told(UtilityPage {
            cursor: Some(cursor),
            ..page()
        });
        let dark = texts(&seen, BLACK).into_iter();
        dark.map(|(word, _)| word).collect::<String>()
    };
    assert_eq!(with(Field::Counts, None, false), "Up");
    assert_eq!(with(Field::Counts, None, true), "");
    assert_eq!(with(Field::Button, None, false), "Start?");
    assert_eq!(with(Field::Time, None, false).len(), 8);
    let begins = Some(Entry::Begins(Begins::InAir));
    assert_eq!(with(Field::Flight, begins, false), "In-Air");
    for place in 0..6 {
        let entry = Some(Entry::Time([1, 2, 3, 4, 5, 6], place));
        let figure = (place + 1).to_string();
        assert_eq!(with(Field::Time, entry, false), figure);
    }
}
