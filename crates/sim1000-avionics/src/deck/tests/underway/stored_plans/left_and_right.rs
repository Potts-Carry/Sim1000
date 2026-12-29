// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What one display has begun with the active plan when the other one changes that.

use super::changed::{A, B};
use super::commented::{GO, UP};
use super::flown::over_three;
use super::*;

/// The softkey of the list that flies a plan.
const ACTIVATE: Act = Act::Softkey(5);

/// What the crew can begin on a display with the cursor in the list: a comment, a waypoint, the lists of them, one
/// that nobody knows, and the question whether to take one out.
const BEGUN: [&[Act]; 5] = [
    &[UP, GO[0], GO[1], GO[2], GO[3]],
    &[Act::SmallFms(2)],
    &[Act::SmallFms(-1), Act::LargeFms(1)],
    &[Act::SmallFms(5), Act::Enter],
    &[Act::Clear, Act::ClearReleased],
];

/// What it can choose in the menu.
const CHOSEN: [&str; 4] = [
    "Delete Flight Plan",
    "Invert Flight Plan",
    "Store Flight Plan",
    "Activate Leg",
];

impl Flight {
    /// Whether something is entered or asked on this display.
    fn is_at_work(&self, on: Display) -> bool {
        self.window(on).is_some() || self.named(on).1.flatten().is_some()
    }
}

/// Everything that can be open in the window of the flight display, each on a flight of its own, while the other
/// display asks whether to fly the plan over A, B and C.
fn at_work() -> Vec<Flight> {
    let begin = |begin: &dyn Fn(&mut Flight)| {
        let mut flight = over_three().with_own();
        flight.work(&[Act::FlightPlan]);
        begin(&mut flight);
        assert!(flight.is_at_work(Display::Flight));
        flight.set_up(&[ACTIVATE]);
        assert!(flight.asks().is_some());
        flight
    };
    let begun = BEGUN.map(|acts| begin(&|flight| flight.work(acts)));
    let chosen = CHOSEN.map(|label| {
        begin(&|flight| {
            flight.work(&[UP, Act::LargeFms(3)]);
            assert!(flight.choose(Display::Flight, label), "{label}");
        })
    });
    begun.into_iter().chain(chosen).collect()
}

/// The plan over A, B and C is flown as it was stored, and nothing else was done.
fn is_untouched(flight: &Flight) {
    assert_eq!(flight.active_plan(), ["A", "B", "C"]);
    assert_eq!(flight.goal(), "B");
    assert!(flight.deck.counted.plan.comment().is_empty());
    assert_eq!(flight.stored.used(), 2);
}

/// The key that confirms leads back to the window then, and does nothing to a plan that the crew has not seen there.
///
/// [2: FPL-237]
#[test]
fn the_window_says_that_the_other_display_has_changed_the_plan() {
    for close in [Act::Enter, Act::Clear] {
        for mut flight in at_work() {
            flight.set_up(&[Act::Enter]);
            assert_eq!(flight.window(Display::Flight), Some(PlanWindow::Modified));
            flight.work(&[Act::LargeFms(1), Act::SmallFms(1)]);
            assert_eq!(flight.window(Display::Flight), Some(PlanWindow::Modified));
            flight.work(&[close]);
            assert_eq!(flight.window(Display::Flight), None);
            flight.step();
            assert_eq!(flight.window(Display::Flight), None);
            is_untouched(&flight);
        }
    }
}

/// Both hands come in one step, that of the other display first.
///
/// [2: FPL-237 limit]
#[test]
fn nothing_is_confirmed_of_a_plan_that_was_changed_in_the_same_step() {
    let enter = |on| Hand {
        on,
        act: Act::Enter,
    };
    for mut flight in at_work() {
        flight.give(&[enter(OTHER_SIDE), enter(Display::Flight)]);
        assert_eq!(flight.window(Display::Flight), Some(PlanWindow::Modified));
        is_untouched(&flight);
    }
    // The other way round: the page is at work, and the window deletes the plan.
    for acts in BEGUN {
        let mut flight = Flight::new(&[&corner]).with_own();
        flight.set_up(&[Act::FlightPlan, Act::PushFms]);
        flight.set_up(acts);
        assert!(flight.is_at_work(OTHER_SIDE));
        flight.work(&[Act::FlightPlan]);
        assert!(flight.choose(Display::Flight, "Delete Flight Plan"));
        flight.give(&[enter(Display::Flight), enter(OTHER_SIDE)]);
        assert_eq!(flight.window(OTHER_SIDE), Some(PlanWindow::Modified));
        assert_eq!(flight.window(Display::Flight), None);
        assert!(flight.active_plan().is_empty());
        assert!(flight.deck.counted.plan.comment().is_empty());
    }
}

/// The window is only open, or something is begun there in the same step after the plan was changed. Neither is lost.
///
/// [2: FPL-237 normal]
#[test]
fn what_is_begun_after_the_change_goes_on() {
    let mut flight = over_three().with_own();
    flight.work(&[Act::FlightPlan]);
    flight.set_up(&[ACTIVATE]);
    let hand = |on, act| Hand { on, act };
    flight.give(&[
        hand(OTHER_SIDE, Act::Enter),
        hand(Display::Flight, Act::LargeFms(-9)),
        hand(Display::Flight, Act::LargeFms(1)),
        hand(Display::Flight, Act::SmallFms(1)),
        hand(Display::Flight, Act::SmallFms(B)),
    ]);
    assert!(matches!(
        flight.window(Display::Flight),
        Some(PlanWindow::Entry { .. })
    ));
    flight.work(&[Act::Enter]);
    assert_eq!(flight.window(Display::Flight), None);
    assert_eq!(flight.active_plan(), ["B", "A", "B", "C"]);
    flight.set_up(&[ACTIVATE, Act::Enter]);
    assert_eq!(flight.window(Display::Flight), None);
}

/// What a display does itself is no news to it, however much that is.
///
/// [2: FPL-237 normal]
#[test]
fn a_display_is_not_told_of_what_it_does_itself() {
    for on in BOTH {
        let mut flight = Flight::new(&[]).with_own();
        flight.work_on(on, &[Act::FlightPlan]);
        if on == OTHER_SIDE {
            flight.work_on(on, &[Act::PushFms]);
        }
        let does = |flight: &mut Flight, acts: &[Act], points: usize| {
            flight.work_on(on, acts);
            assert_eq!(flight.window(on), None, "{on:?} {acts:?}");
            assert_eq!(flight.active_plan().len(), points, "{on:?} {acts:?}");
        };
        does(
            &mut flight,
            &[Act::SmallFms(1), Act::SmallFms(A), Act::Enter],
            1,
        );
        does(
            &mut flight,
            &[Act::SmallFms(1), Act::SmallFms(B), Act::Enter],
            2,
        );
        does(&mut flight, &[UP], 2);
        does(&mut flight, &GO, 2);
        assert_eq!(flight.deck.counted.plan.comment().as_str(), "GO");
        let take_out = [Act::LargeFms(1), Act::Clear, Act::ClearReleased, Act::Enter];
        does(&mut flight, &take_out, 1);
        for (label, points) in [("Invert Flight Plan", 1), ("Delete Flight Plan", 0)] {
            assert!(flight.choose(on, label));
            does(&mut flight, &[Act::Enter], points);
        }
    }
}
