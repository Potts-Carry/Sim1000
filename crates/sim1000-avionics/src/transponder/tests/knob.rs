// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A code that is entered with the knob for groups and pages.

use super::*;

/// How long a code of the knob waits, in words of its own.
const TAKES_EFFECT: Duration = Duration::from_secs(10);
const LEVEL_TIME: Duration = Duration::from_secs(45);
/// The slot of the messages.
const ALERTS: u8 = 12;

impl Flight {
    /// Has the level of the digits open and no digit entered.
    fn for_a_code() -> Self {
        let mut flight = Self::new();
        flight.digits(&[]);
        flight
    }

    /// The digits, and those on which the cursor is.
    fn entry(&self) -> ([u8; 4], Option<Pair>) {
        (self.shows(), self.status().cursor)
    }
}

/// [2: CNS-135] [2: CNS-201]
#[test]
fn the_knob_enters_two_digits_at_a_time_and_the_key_completes_the_code() {
    let mut flight = Flight::for_a_code();
    assert_eq!(flight.entry(), ([4, 5, 2, 1], None));
    flight.does(Act::SmallFms(1));
    assert_eq!(flight.entry(), ([4, 6, 9, 9], Some(Pair::First)));
    flight.does(Act::SmallFms(-6));
    assert_eq!(flight.entry(), ([4, 0, 9, 9], Some(Pair::First)));
    // Half a code is none.
    flight.does(Act::Enter);
    assert_eq!(flight.entry(), ([4, 0, 9, 9], Some(Pair::First)));
    flight.does(Act::LargeFms(1));
    assert_eq!(flight.entry(), ([4, 0, 2, 1], Some(Pair::Last)));
    flight.does(Act::SmallFms(7));
    assert_eq!(flight.entry(), ([4, 0, 3, 0], Some(Pair::Last)));
    // The cursor goes back, and what was entered stays.
    flight.does(Act::LargeFms(-1));
    flight.does(Act::SmallFms(1));
    assert_eq!(flight.entry(), ([4, 1, 3, 0], Some(Pair::First)));
    assert_eq!(flight.asked, []);
    flight.does(Act::Enter);
    assert_eq!(flight.codes(), [0o4130]);
    assert_eq!(flight.entry(), ([4, 1, 3, 0], None));
    flight.wait(TAKES_EFFECT + PATIENCE);
    assert_eq!(flight.codes(), [0o4130]);
}

/// [2: CNS-137] [2: CNS-201 limit]
#[test]
fn a_code_of_the_knob_takes_effect_by_itself_after_ten_seconds() {
    let mut flight = Flight::for_a_code();
    // The last two digits alone can be changed too.
    flight.does(Act::LargeFms(1));
    flight.does(Act::SmallFms(1));
    flight.wait(TAKES_EFFECT - STEP);
    assert_eq!(flight.entry(), ([4, 5, 2, 2], Some(Pair::Last)));
    assert_eq!(flight.asked, []);
    flight.press(&[]);
    assert_eq!(flight.codes(), [0o4522]);
    // One that lacks digits ends instead, and each turn begins the time anew.
    let mut flight = Flight::for_a_code();
    flight.does(Act::SmallFms(1));
    flight.wait(NEXT_DIGIT - STEP);
    flight.does(Act::SmallFms(1));
    flight.wait(NEXT_DIGIT);
    assert_eq!(flight.shows(), [4, 7, 9, 9]);
    flight.press(&[]);
    assert_eq!(flight.entry(), ([4, 5, 2, 1], None));
    flight.wait(TAKES_EFFECT);
    assert_eq!(flight.asked, []);
}

/// [2: CNS-201 limit]
#[test]
fn after_the_last_value_of_two_digits_comes_the_first() {
    let mut flight = Flight::for_a_code();
    let turns = [(0o77 - 0o45, [7, 7]), (1, [0, 0]), (-1, [7, 7])];
    for (clicks, [high, low]) in turns {
        flight.does(Act::SmallFms(clicks));
        assert_eq!(flight.shows(), [high, low, 9, 9]);
    }
    for clicks in [i8::MIN, i8::MAX] {
        flight.does(Act::SmallFms(clicks));
        assert!(flight.shows()[..2].iter().all(|digit| *digit < 8));
    }
}

/// [2: CNS-136]
#[test]
fn before_it_is_complete_a_code_of_the_knob_is_taken_back() {
    for act in [Act::Clear, Act::PushFms] {
        for is_whole in [false, true] {
            let mut flight = Flight::new();
            flight.does(Act::FlightPlan);
            flight.digits(&[]);
            flight.does(Act::SmallFms(3));
            if is_whole {
                flight.does(Act::LargeFms(1));
                flight.does(Act::SmallFms(3));
            }
            flight.does(act);
            assert_eq!(flight.entry(), ([4, 5, 2, 1], None), "{act:?} {is_whole}");
            assert!(flight.has_plan());
            flight.wait(TAKES_EFFECT + PATIENCE);
            assert_eq!(flight.asked, []);
        }
    }
}

/// [2: CNS-123] [2: CNS-201]
#[test]
fn a_code_begun_with_one_is_not_completed_with_the_other() {
    let mut flight = Flight::for_a_code();
    flight.press(&[digit(1), digit(2)]);
    for act in [Act::SmallFms(1), Act::LargeFms(1), Act::SmallFms(1)] {
        flight.does(act);
        assert_eq!(flight.entry(), ([1, 2, 9, 9], None));
    }
    let mut flight = Flight::for_a_code();
    flight.does(Act::SmallFms(1));
    let others = [digit(0), digit(7), BKSP];
    for slot in others {
        assert_eq!(flight.key(slot).look, Look::Subdued);
        flight.press(&[slot]);
        assert_eq!(flight.entry(), ([4, 6, 9, 9], Some(Pair::First)));
    }
    assert_eq!(flight.key(IDENTIFY).look, Look::Plain);
    flight.does(Act::Clear);
    assert!(
        others
            .iter()
            .all(|slot| flight.key(*slot).look == Look::Plain)
    );
}

/// The one that the crew opened last has the knob.
///
/// [2: CNS-201]
#[test]
fn a_window_that_is_opened_takes_the_knob_and_gives_it_back() {
    let former = ([4, 5, 2, 1], None);
    for opens in [
        Act::FlightPlan,
        Act::DirectTo,
        Act::Menu,
        Act::Softkey(ALERTS),
    ] {
        let mut flight = Flight::for_a_code();
        flight.does(Act::SmallFms(1));
        flight.does(opens);
        assert_eq!(flight.entry(), former, "{opens:?}");
        flight.does(Act::SmallFms(1));
        assert_eq!(flight.entry(), former, "{opens:?}");
        // The same key closes the window.
        flight.does(opens);
        flight.does(Act::SmallFms(1));
        assert_eq!(flight.shows(), [4, 6, 9, 9], "{opens:?}");
    }
    // A code that is whole goes on behind the window, whose key it is now that takes back.
    let mut flight = Flight::for_a_code();
    flight.does(Act::LargeFms(1));
    flight.does(Act::SmallFms(1));
    flight.does(Act::FlightPlan);
    flight.does(Act::Clear);
    assert!(!flight.has_plan());
    assert_eq!(flight.shows(), [4, 5, 2, 2]);
    flight.wait(TAKES_EFFECT);
    assert_eq!(flight.codes(), [0o4522]);
}

/// The key Code takes the knob from a window that is open already, and so that can be closed meanwhile.
///
/// [2: CNS-201 limit]
#[test]
fn a_code_goes_on_when_the_window_behind_it_is_closed() {
    for key in [
        Act::FlightPlan,
        Act::DirectTo,
        Act::Menu,
        Act::Softkey(ALERTS),
    ] {
        let mut flight = Flight::new();
        flight.does(key);
        flight.digits(&[]);
        flight.does(Act::SmallFms(1));
        let begun = ([4, 6, 9, 9], Some(Pair::First));
        assert_eq!(flight.entry(), begun, "{key:?}");
        flight.does(key);
        assert!(!flight.has_plan());
        assert_eq!(flight.entry(), begun, "{key:?}");
        flight.does(Act::SmallFms(1));
        assert_eq!(flight.shows(), [4, 7, 9, 9], "{key:?}");
    }
}

/// [2: CNS-125] [2: CNS-197] [2: CNS-201]
#[test]
fn the_digits_stay_while_the_knob_is_turned_and_leaving_them_ends_the_code() {
    let mut flight = Flight::for_a_code();
    for _ in 0..6 {
        flight.wait(NEXT_DIGIT - STEP);
        flight.does(Act::SmallFms(1));
    }
    assert_eq!(flight.shows(), [5, 3, 9, 9]);
    flight.press(&[BACK]);
    assert_eq!(flight.entry(), ([4, 5, 2, 1], None));
    flight.does(Act::SmallFms(1));
    assert_eq!(flight.entry(), ([4, 5, 2, 1], None));
    flight.press(&[CODE]);
    flight.does(Act::SmallFms(1));
    flight.does(Act::Clear);
    flight.wait(LEVEL_TIME - STEP);
    assert_eq!(flight.key(BACK).label, "Back");
    flight.press(&[]);
    assert_eq!(flight.key(BACK).label, "Nearest");
}

/// [2: CNS-201 failure]
#[test]
fn a_transponder_that_has_failed_takes_no_code_from_the_knob() {
    let mut flight = Flight::for_a_code();
    flight.does(Act::LargeFms(1));
    let had = flight.has;
    flight.has = readings::Transponder::default();
    flight.press(&[]);
    for act in [Act::SmallFms(1), Act::LargeFms(1), Act::Enter] {
        flight.does(act);
    }
    flight.has = had;
    flight.wait(TAKES_EFFECT + PATIENCE);
    assert_eq!(flight.entry(), ([4, 5, 2, 1], None));
    assert_eq!(flight.asked, []);
}
