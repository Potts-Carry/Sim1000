// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::Readings;
use avionics_base::step::{Events, HandedOver};
use avionics_base::time::{STEP, Time};

use super::*;
use crate::deck::{Deck, Hand};
use crate::softkeys::Display;
use crate::unit::Act;

/// A deck with one waypoint of the crew, whose name is B.
struct Flown {
    deck: Box<Deck>,
    now: Time,
}

/// Opens an entry and enters the B.
const ENTER_B: [Act; 2] = [Act::SmallFms(3), Act::Enter];

impl Flown {
    fn new() -> Self {
        let mut points = UserPoints::default();
        assert!(points.make(name("B"), LatLon::new(1.6, 0.1)));
        Self {
            deck: Box::new(Deck::default().with_user_points(points)),
            now: Time::START,
        }
    }

    fn work(&mut self, on: Display, acts: &[Act]) {
        self.now = self.now.after(STEP);
        let hands: Vec<_> = acts.iter().map(|act| Hand { on, act: *act }).collect();
        let handed = HandedOver::new(Events::new().last(), &Readings::NONE);
        self.deck.step(self.now, handed, &hands).unwrap();
    }

    fn points(&self) -> usize {
        self.deck.navigation().plan().legs().len()
    }

    /// Whether the flight display has its window, with a cursor, and something over it.
    fn left(&self) -> [bool; 3] {
        let shown = self.deck.flight_display().unwrap().unit.shown();
        let cursor = shown.plan.and_then(|plan| plan.cursor);
        [
            shown.plan.is_some(),
            cursor.is_some(),
            shown.plan.is_some_and(|plan| plan.window.is_some()),
        ]
    }

    fn right(&self) -> [bool; 3] {
        let shown = self.deck.multi_function_display().unwrap().unit.shown();
        let cursor = shown.plan.and_then(|plan| plan.cursor);
        [
            shown.plan.is_some(),
            cursor.is_some(),
            shown.plan.is_some_and(|plan| plan.window.is_some()),
        ]
    }
}

/// Its cursor is there with the window, and both displays have the same plan.
///
/// [2: FPL-045] [2: FPL-041]
#[test]
fn on_the_flight_display_the_window_takes_a_waypoint_without_a_push() {
    let mut flown = Flown::new();
    let on = Display::Flight;
    flown.work(on, &ENTER_B);
    assert_eq!((flown.left(), flown.points()), ([false; 3], 0));
    flown.work(on, &[Act::FlightPlan]);
    assert_eq!(flown.left(), [true, true, false]);
    flown.work(on, &[Act::SmallFms(1)]);
    assert_eq!(flown.left(), [true; 3]);
    // The key that takes back closes one after the other.
    flown.work(on, &[Act::Clear]);
    assert_eq!(flown.left(), [true, true, false]);
    flown.work(on, &ENTER_B);
    assert_eq!((flown.left(), flown.points()), ([true, true, false], 1));
    let there = flown.deck.navigation().plan().legs()[0]
        .ends_at()
        .unwrap()
        .at;
    assert_eq!(there, LatLon::new(1.6, 0.1));
    // The cursor is on the line below, where there is nothing to take out.
    flown.work(on, &[Act::Clear]);
    assert_eq!(flown.left(), [false; 3]);
    flown.work(on, &[Act::FlightPlan, Act::LargeFms(-1), Act::Clear]);
    assert_eq!(flown.left(), [true; 3]);
    flown.work(on, &[Act::Enter]);
    assert_eq!((flown.left(), flown.points()), ([true, true, false], 0));
    // Closed and opened, nothing of an entry is left.
    flown.work(on, &[Act::SmallFms(1), Act::FlightPlan]);
    assert_eq!(flown.left(), [false; 3]);
    flown.work(on, &[Act::FlightPlan]);
    assert_eq!(flown.left(), [true, true, false]);
}

/// There a push of the knob brings the cursor and takes it away. Without it the knob turns the pages.
///
/// [2: FPL-042] [2: FPL-041]
#[test]
fn on_the_other_display_the_knob_is_pushed_first() {
    let mut flown = Flown::new();
    let on = Display::MultiFunction;
    flown.work(on, &[Act::PushFms, Act::FlightPlan]);
    assert_eq!(flown.right(), [true, false, false]);
    flown.work(on, &[Act::PushFms]);
    assert_eq!(flown.right(), [true, true, false]);
    flown.work(on, &[Act::SmallFms(1)]);
    assert_eq!(flown.right(), [true; 3]);
    flown.work(on, &[Act::PushFms]);
    assert_eq!(flown.right(), [true, false, false]);
    flown.work(on, &[Act::PushFms]);
    flown.work(on, &ENTER_B);
    assert_eq!((flown.right(), flown.points()), ([true, true, false], 1));
    flown.work(on, &[Act::LargeFms(-1), Act::Clear, Act::ClearReleased]);
    assert_eq!(flown.right(), [true; 3]);
    flown.work(on, &[Act::Enter]);
    assert_eq!(flown.points(), 0);
    // Over an open menu the knob belongs to that.
    flown.work(on, &[Act::Menu, Act::SmallFms(1), Act::LargeFms(1)]);
    assert_eq!(flown.right(), [true, true, false]);
    // The page goes and takes the cursor along.
    flown.work(on, &[Act::Clear, Act::ClearReleased, Act::FlightPlan]);
    assert_eq!(flown.right(), [false; 3]);
    flown.work(on, &[Act::FlightPlan]);
    assert_eq!(flown.right(), [true, false, false]);
    flown.work(on, &[Act::SmallFms(2)]);
    assert_eq!(flown.right(), [false; 3]);
}

/// On the page the menu needs no cursor, and what it asks does not either.
///
/// [2: FPL-203] [2: FPL-199]
#[test]
fn on_the_page_the_menu_works_without_a_cursor() {
    let mut flown = Flown::new();
    let on = Display::MultiFunction;
    flown.work(on, &[Act::FlightPlan, Act::PushFms]);
    flown.work(on, &ENTER_B);
    flown.work(on, &[Act::PushFms, Act::Menu, Act::Enter]);
    assert_eq!((flown.right(), flown.points()), ([true, false, true], 1));
    // A push of the knob takes it away and brings no cursor.
    flown.work(on, &[Act::PushFms]);
    assert_eq!(flown.right(), [true, false, false]);
    // Either ring goes to the other answer, and not to another page.
    for ring in [Act::LargeFms(1), Act::SmallFms(1)] {
        flown.work(on, &[Act::Menu, Act::Enter, ring]);
        assert_eq!(flown.right(), [true, false, true]);
        flown.work(on, &[Act::Enter]);
        assert_eq!((flown.right(), flown.points()), ([true, false, false], 1));
    }
    flown.work(on, &[Act::Menu, Act::Enter, Act::Enter]);
    assert_eq!((flown.right(), flown.points()), ([true, false, false], 0));
    // Nothing is left to do: the menu stays.
    flown.work(on, &[Act::Menu, Act::Enter]);
    let shown = flown.deck.multi_function_display().unwrap().unit.shown();
    assert!(shown.menu.is_some_and(|menu| menu.chosen().is_none()));
}

/// [2: FPL-203] [2: FPL-153]
#[test]
fn on_the_flight_display_the_window_has_the_menu() {
    let mut flown = Flown::new();
    let on = Display::Flight;
    let menu = |flown: &Flown| {
        let shown = flown.deck.flight_display().unwrap().unit.shown();
        (
            shown.plan.and_then(|plan| plan.menu).is_some(),
            shown.references.is_some(),
        )
    };
    flown.work(on, &[Act::Menu]);
    assert_eq!(menu(&flown), (false, false));
    flown.work(on, &[Act::FlightPlan]);
    flown.work(on, &ENTER_B);
    flown.work(on, &[Act::Menu]);
    assert_eq!(menu(&flown), (true, false));
    // A push of the knob leads back to the window.
    flown.work(on, &[Act::PushFms]);
    assert_eq!(
        (menu(&flown), flown.left()),
        ((false, false), [true, true, false])
    );
    flown.work(on, &[Act::Menu, Act::Enter]);
    assert_eq!((menu(&flown), flown.left()), ((false, false), [true; 3]));
    flown.work(on, &[Act::Enter]);
    assert_eq!((flown.left(), flown.points()), ([true, true, false], 0));
    // It goes with the window.
    flown.work(on, &[Act::Menu, Act::FlightPlan, Act::FlightPlan]);
    assert_eq!(
        (menu(&flown), flown.left()),
        ((false, false), [true, true, false])
    );
}

/// What was not confirmed does not come back when the menu closes, whether it was a question or a name.
///
/// [2: FPL-045 limit]
#[test]
fn the_menu_drops_what_was_not_confirmed_on_either_display() {
    for on in [Display::Flight, Display::MultiFunction] {
        let mut flown = Flown::new();
        flown.work(on, &[Act::FlightPlan]);
        if on == Display::MultiFunction {
            flown.work(on, &[Act::PushFms]);
        }
        flown.work(on, &ENTER_B);
        for unconfirmed in [&[Act::LargeFms(-9), Act::Clear][..], &[Act::SmallFms(3)]] {
            let has_window = |flown: &Flown| match on {
                Display::Flight => flown.left()[2],
                Display::MultiFunction => flown.right()[2],
            };
            flown.work(on, unconfirmed);
            assert!(has_window(&flown));
            flown.work(on, &[Act::Menu]);
            assert!(!has_window(&flown));
            flown.work(on, &[Act::Clear, Act::ClearReleased]);
            assert_eq!((has_window(&flown), flown.points()), (false, 1));
        }
    }
}
