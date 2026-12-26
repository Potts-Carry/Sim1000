// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::utility::{Cursor, Utility, Words};

use super::*;
use crate::seen::{Seen, right, texts};

fn seen(scheduled: Scheduled, cursor: Option<Cursor>) -> Vec<Seen> {
    let mut page = Utility::default().page(cursor);
    page.scheduled[0] = scheduled;
    let scenes = right(&MultiFunctionDisplay {
        utility: Some(page),
        ..MultiFunctionDisplay::default()
    });
    scenes[6].clone()
}

/// What stands in these colours in the box on the line at `y`, from the left, and where it begins.
fn line(seen: &[Seen], y: f32, colours: &[Rgba8]) -> String {
    let mut all: Vec<_> = colours
        .iter()
        .flat_map(|colour| texts(seen, *colour))
        .filter(|(_, at)| at[0] > BOX_X && (at[1] - y).abs() < 2.5)
        .collect();
    all.sort_by(|(_, a), (_, b)| a[0].total_cmp(&b[0]));
    all.into_iter().map(|(text, _)| text).collect()
}

fn event() -> Scheduled {
    let mut set = Scheduled {
        words: Words::new("CALL HOME").unwrap(),
        kind: Kind::Event,
        clock: Some([14, 5]),
        ..Scheduled::default()
    };
    set.day = Some(date(2026, 12, 26));
    set
}

fn date(year: i32, month: u8, day: u8) -> avionics_base::calendar::Date {
    avionics_base::calendar::Date { year, month, day }
}

const ALL: [Rgba8; 4] = [WHITE, CYAN, LABEL, BLACK];

/// [2: SYS-367, SYS-441]
#[test]
fn four_messages_stand_there_and_an_empty_one_has_dashes() {
    let seen = seen(Scheduled::default(), None);
    for number in 0..4_u8 {
        let top = FIRST + NEXT * f32::from(number);
        let said = [0.0, 1.0, 2.0, 3.0].map(|down| line(&seen, top + PITCH * down, &ALL));
        let dashes = format!("Message{}", "_".repeat(LETTERS));
        let expected = [
            &dashes,
            "TypeOne Time",
            "Time___:__:__",
            "Remaining___:__:__",
        ];
        assert_eq!(said, expected);
        // The first that is free is to be entered next.
        let cyan = line(&seen, top, &[CYAN]);
        assert_eq!(cyan.is_empty(), number > 0);
    }
    assert_eq!(line(&seen, EDGES[0], &[WHITE]), "Scheduler");
}

/// [2: SYS-367, SYS-368, SYS-369, SYS-370]
#[test]
fn a_message_shows_its_words_its_kind_its_time_and_what_remains() {
    let mut set = Scheduled {
        words: Words::new("SWITCH TANKS").unwrap(),
        kind: Kind::Periodic,
        timer: Some(std::time::Duration::from_secs(1_800)),
        remaining: Some(std::time::Duration::from_secs(1_799)),
        ..Scheduled::default()
    };
    let lines = |set| {
        let seen = seen(set, None);
        [0.0, 1.0, 2.0, 3.0].map(|down| line(&seen, FIRST + PITCH * down, &[WHITE]))
    };
    let expected = ["SWITCH TANKS", "Periodic", "000:30:00", "000:29:59"];
    assert_eq!(lines(set), expected);
    set = event();
    let expected = ["CALL HOME", "Event", "26-DEC-26  14:05UTC", "___:__:__"];
    assert_eq!(lines(set), expected);
    set.day = Some(date(2009, 1, 3));
    assert_eq!(lines(set)[2], "03-JAN-09  14:05UTC");
    (set.day, set.clock) = (None, None);
    assert_eq!(lines(set)[2], "__-___-__  __:__UTC");
}

/// [2: SYS-044, SYS-045, SYS-367]
#[test]
fn the_cursor_stands_on_a_part_or_on_one_place_of_an_entry() {
    let lit = |part, entry, down: f32| {
        let field = Field::Scheduled(0, part);
        let cursor = |is_dark| {
            let cursor = Cursor {
                field,
                entry,
                is_dark,
            };
            let seen = seen(event(), Some(cursor));
            line(&seen, FIRST + PITCH * down, &[BLACK])
        };
        assert_eq!(cursor(true), "", "in the dark half of the flashing");
        cursor(false)
    };
    assert_eq!(lit(Part::Words, None, 0.0), "CALL HOME");
    let mut letters = [b' '; LETTERS];
    letters[2] = b'X';
    assert_eq!(lit(Part::Words, Some(Entry::Words(letters, 2)), 0.0), "X");
    assert_eq!(lit(Part::Words, Some(Entry::Words(letters, 3)), 0.0), "_");
    assert_eq!(
        lit(Part::Kind, Some(Entry::Kind(Kind::OneTime)), 1.0),
        "One Time"
    );
    assert_eq!(lit(Part::Time, None, 2.0), "26-DEC-26");
    let day = date(2027, 2, 9);
    for (place, said) in ["09", "FEB", "27"].into_iter().enumerate() {
        assert_eq!(lit(Part::Time, Some(Entry::Day(day, place)), 2.0), said);
    }
    assert_eq!(lit(Part::Clock, None, 2.0), "14:05");
    for (place, said) in ["07", "08"].into_iter().enumerate() {
        assert_eq!(
            lit(Part::Clock, Some(Entry::Clock([7, 8], place)), 2.0),
            said
        );
    }
}

/// [2: SYS-369]
#[test]
fn each_figure_of_a_timer_can_be_under_the_cursor() {
    for (place, figure) in (1..8_u8).enumerate() {
        let cursor = Cursor {
            field: Field::Scheduled(0, Part::Time),
            entry: Some(Entry::Timer([1, 2, 3, 4, 5, 6, 7], place)),
            is_dark: false,
        };
        let seen = seen(Scheduled::default(), Some(cursor));
        let y = FIRST + PITCH * 2.0;
        assert_eq!(line(&seen, y, &[BLACK]), figure.to_string());
        assert_eq!(line(&seen, y, &[BLACK, CYAN]), "123:45:67");
    }
}
