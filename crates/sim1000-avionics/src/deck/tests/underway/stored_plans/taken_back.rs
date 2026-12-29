// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A flight that is taken back to a deck of before, which the stored plans are not.

use std::vec;

use super::changed::{A, ACTIVATE, B, EDIT, NEW, NEW_POINT};
use super::*;

/// The deck as it is now.
fn deck_of(flight: &Flight) -> Box<Deck> {
    let mut deck = Box::<Deck>::default();
    deck.copy_from(&flight.deck);
    deck
}

/// The flight can be taken back to a deck that had another plan open, or the same before it was changed.
#[test]
fn a_deck_that_is_taken_back_does_not_go_on_with_another_plan() {
    let mut flight = with_three().with_own();
    flight.set_up(&[Act::PushFms, EDIT, Act::LargeFms(2)]);
    let before = deck_of(&flight);
    flight.enter(B);
    flight.deck.copy_from(&before);
    flight.step();
    assert_eq!(flight.window(OTHER_SIDE), Some(PlanWindow::Modified));
    assert_eq!(flight.idents(), ["B", "A", "B"]);
    // Now another one is open there.
    flight.set_up(&[Act::PushFms, Act::PushFms]);
    flight.set_up(&[Act::LargeFms(1), EDIT]);
    flight.deck.copy_from(&before);
    flight.set_up(&[Act::SmallFms(1)]);
    assert_eq!(flight.title(), "Flight Plan Catalog");
    assert_eq!(flight.catalogue().cursor, Some(0));
    assert_eq!([flight.lies(1), flight.lies(2)], [["C", "D"], ["E", "F"]]);
}

/// The plan that was open is deleted, and another one is stored at its place. The page closes, and the hand is lost.
#[test]
fn a_plan_that_was_deleted_is_not_written_over_another_one() {
    let ways: [&dyn Fn(&mut Flight); 2] =
        [&|flight| flight.set_up(&[DELETE, Act::Enter]), &|flight| {
            flight.says.on_ground = Some(true);
            assert!(flight.choose(OTHER_SIDE, "Delete All"));
            flight.set_up(&[Act::Enter]);
        }];
    for delete in ways {
        let mut flight = with_three().with_own();
        flight.set_up(&[Act::PushFms, EDIT, Act::LargeFms(2), Act::SmallFms(1)]);
        flight.set_up(&[Act::SmallFms(B)]);
        let before = deck_of(&flight);
        flight.set_up(&[Act::PushFms, Act::PushFms]);
        delete(&mut flight);
        assert_eq!(flight.stored.keep(&through(&["X", "Y"])), Ok(0));
        flight.deck = before;
        flight.set_up(&[Act::Enter]);
        assert_eq!(flight.title(), "Flight Plan Catalog");
        assert_eq!(flight.lies(0), ["X", "Y"]);
    }
    // One at another place has nothing to do with it.
    let mut flight = with_three().with_own();
    flight.set_up(&[Act::PushFms, EDIT]);
    let before = deck_of(&flight);
    flight.stored.delete(1).unwrap();
    flight.deck = before;
    flight.enter(B);
    assert_eq!(flight.lies(0), ["B", "A", "B"]);
}

/// Without its last point the plan has lost its place, which another one has now. The page goes on with a blank one.
#[test]
fn a_plan_that_has_lost_its_place_goes_to_another_one() {
    let mut flight = with_three().with_own();
    flight.stored.keep(&through(&["D"])).unwrap();
    flight.set_up(&[Act::PushFms, Act::LargeFms(3), EDIT, Act::LargeFms(2)]);
    let before = deck_of(&flight);
    flight.set_up(&[Act::Clear, Act::ClearReleased, Act::Enter]);
    assert_eq!(flight.stored.keep(&through(&["X", "Y"])), Ok(3));
    flight.deck = before;
    flight.step();
    assert_eq!(flight.window(OTHER_SIDE), Some(PlanWindow::Modified));
    flight.set_up(&[Act::Enter]);
    flight.enter(B);
    assert_eq!(
        (flight.lies(3), flight.lies(4)),
        (vec!["X".to_owned(), "Y".to_owned()], vec!["B".to_owned()])
    );
    assert_eq!(flight.stored_page().number, 5);
}

/// What was entered was meant for the plan as it was. The hand comes in the first step, before the page can say so.
///
/// [2: FPL-237 limit]
#[test]
fn what_was_entered_is_not_confirmed_in_a_plan_that_is_another_now() {
    let mut flight = with_three().with_own();
    flight.set_up(&[Act::PushFms, Act::LargeFms(1), EDIT]);
    flight.set_up(&[NEW_POINT, Act::SmallFms(B)]);
    let before = deck_of(&flight);
    flight.set_up(&[Act::PushFms]);
    flight.enter(A);
    assert_eq!(flight.lies(1), ["A", "C", "D"]);
    flight.deck = before;
    flight.set_up(&[Act::Enter]);
    assert_eq!(flight.window(OTHER_SIDE), Some(PlanWindow::Modified));
    assert_eq!(flight.lies(1), ["A", "C", "D"]);
}

/// Nor does the menu that was open then stand over what the page says.
#[test]
fn the_menu_closes_when_the_plan_is_another_now() {
    let mut flight = with_three().with_own();
    flight.set_up(&[Act::PushFms, EDIT, Act::LargeFms(2), Act::Menu]);
    assert!(flight.right().menu.is_some());
    let before = deck_of(&flight);
    flight.set_up(&[Act::Clear, Act::ClearReleased]);
    flight.enter(B);
    flight.deck = before;
    flight.step();
    assert_eq!(flight.window(OTHER_SIDE), Some(PlanWindow::Modified));
    assert_eq!(flight.right().menu, None);
}

/// The page was taken back to before the plan was moved to the next free place.
#[test]
fn the_plan_that_is_flown_is_the_one_on_the_page() {
    let mut flight = with_three().with_own();
    flight.set_up(&[NEW]);
    let before = deck_of(&flight);
    assert_eq!(flight.stored.keep(&through(&["X", "Y"])), Ok(3));
    flight.enter(B);
    assert_eq!(flight.lies(4), ["B"]);
    flight.deck = before;
    flight.set_up(&[ACTIVATE]);
    assert_eq!(flight.stored_page().number, 5);
    flight.set_up(&[Act::Enter]);
    assert_eq!(flight.active_plan(), ["B"]);
}
