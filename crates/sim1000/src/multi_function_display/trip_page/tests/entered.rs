// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew enters on the page.

use avionics_base::readings::Readings;
use avionics_base::step::{EventNumber, HandedOver};
use avionics_base::time::{STEP, Time};
use sim1000_avionics::deck::{Deck, Hand};
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::unit::Act;

use super::*;

/// What is seen after these hands in one step, on a deck that nobody tells anything, as soon as the cursor is bright.
fn worked(acts: &[Act]) -> Vec<Seen> {
    seen(worked_after(&[], acts))
}

/// The page itself, also after these softkeys of the flight display.
fn worked_after(keys: &[u8], acts: &[Act]) -> TripPage {
    let open = [Act::LargeFms(3), Act::SmallFms(-1)];
    let keys = keys.iter().map(|key| (Display::Flight, Act::Softkey(*key)));
    let acts = open.iter().chain(acts);
    let hands = keys.chain(acts.map(|act| (Display::MultiFunction, *act)));
    let hands: Vec<_> = hands.map(|(on, act)| Hand { on, act }).collect();
    let (mut deck, mut now) = (Box::<Deck>::default(), Time::START.after(STEP));
    let mut step = |hands: &[Hand]| {
        now = now.after(STEP);
        let handed = HandedOver::new(EventNumber::default(), &Readings::NONE);
        deck.step(now, handed, hands, &EmptyNavDb).unwrap();
        deck.multi_function_display()
            .unwrap()
            .unit
            .shown()
            .trip
            .unwrap()
    };
    let mut page = step(&hands);
    while page.cursor.is_some_and(|cursor| cursor.is_dark) {
        page = step(&[]);
    }
    page
}

/// [2: TRP-031] [2: TRP-041]
#[test]
fn the_figures_that_are_entered_have_their_signs_between_them() {
    let at = |field: i8| {
        let mut hands = vec![Act::Softkey(6), Act::PushFms];
        hands.extend([Act::LargeFms(field), Act::SmallFms(1)]);
        worked(&hands)
    };
    for (field, column, number, said) in [
        (2, LEFT, 0, "10:00UTC"),
        (3, LEFT, 1, "100KT"),
        (4, LEFT, 2, "10.0GAL/HR"),
        (5, LEFT, 3, "100GAL"),
        (6, RIGHT, 0, "100KT"),
        (7, RIGHT, 1, "-00000FT"),
        (8, RIGHT, 2, "10.00IN"),
        (9, RIGHT, 3, "-000\u{b0}C"),
    ] {
        let seen = at(field);
        assert_eq!(line(&seen, column, number).1, said, "{field}");
        assert_eq!(
            (texts(&seen, BLACK).len(), areas(&seen, CYAN).len()),
            (1, 1)
        );
    }
    let hectopascals = [4, 6, 3];
    let hands = [
        Act::Softkey(6),
        Act::PushFms,
        Act::LargeFms(8),
        Act::SmallFms(1),
    ];
    assert_eq!(
        line(&seen(worked_after(&hectopascals, &hands)), RIGHT, 2).1,
        "1000HPA"
    );
}

/// [2: TRP-037]
#[test]
fn the_letters_of_a_name_stand_where_the_name_does() {
    let seen = worked(&[Act::Softkey(9), Act::SmallFms(1), Act::SmallFms(1)]);
    let letters = words(&seen, WAY_Y);
    assert_eq!(letters[0].1, BLACK, "{letters:?}");
    assert_eq!(areas(&seen, CYAN).len(), 1);
}

/// With the clock of twelve hours the time is entered as one of the whole day, and the half that stood there goes.
///
/// [2: TRP-041]
#[test]
fn a_time_that_is_entered_has_no_half_of_the_day() {
    let hands = [Act::Softkey(6), Act::PushFms, Act::LargeFms(2)];
    let mut shown = worked_after(&[], &hands);
    shown.told_in.0 = TimeFormat::LocalTwelve;
    shown.departure = clock_at(9, 0);
    assert_eq!(line(&seen(shown), LEFT, 0).1, "09:00AM");
    let entering = worked_after(&[], &[&hands[..], &[Act::SmallFms(1)]].concat());
    shown.cursor = entering.cursor;
    assert_eq!(line(&seen(shown), LEFT, 0).1, "10:00LCL");
}
