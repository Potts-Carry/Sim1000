// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::navdata::EmptyNavDb;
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

/// Without a cursor the menu of the page begins with `Cancel VNV`. From there this goes to `Delete Flight Plan`.
const TO_DELETE: Act = Act::LargeFms(1);

impl Flown {
    fn new() -> Self {
        Self::knowing(&["B"])
    }

    /// With waypoints of these names, one north of the other.
    fn knowing(names: &[&str]) -> Self {
        let mut points = UserPoints::default();
        for (one, north) in names.iter().zip(0_u8..) {
            let at = LatLon::new(1.6 + f64::from(north), 0.1);
            assert!(points.make(name(one), at));
        }
        let mut deck = Box::<Deck>::default();
        deck.take_user_points(&points);
        Self {
            deck,
            now: Time::START,
        }
    }

    fn work(&mut self, on: Display, acts: &[Act]) {
        let hands: Vec<_> = acts.iter().map(|act| Hand { on, act: *act }).collect();
        self.hands(&hands);
    }

    /// All of them in one step.
    fn hands(&mut self, hands: &[Hand]) {
        self.now = self.now.after(STEP);
        let handed = HandedOver::new(Events::new().last(), &Readings::NONE);
        self.deck
            .step(self.now, handed, hands, &EmptyNavDb)
            .unwrap();
    }

    fn points(&self) -> usize {
        self.deck.navigation().plan().legs().len()
    }

    /// Whether the flight display has its window, with a cursor, and something over it.
    fn left(&self) -> [bool; 3] {
        let shown = self.deck.flight_display().unwrap().unit.shown();
        let cursor = shown.plan().and_then(|plan| plan.cursor);
        [
            shown.plan().is_some(),
            cursor.is_some(),
            shown.plan().is_some_and(|plan| plan.window.is_some()),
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
    flown.work(on, &[Act::FlightPlan, Act::Clear]);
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

/// The waypoint would go in before the active leg otherwise, or before the first line without one, where nobody
/// has put the cursor.
///
/// [2: FPL-088] [2: FPL-085]
#[test]
fn an_entry_goes_with_its_line_that_the_other_display_takes_out() {
    let (left, right) = (Display::Flight, Display::MultiFunction);
    let take_out = [
        Act::LargeFms(-1),
        Act::Clear,
        Act::ClearReleased,
        Act::Enter,
    ];
    for is_at_once in [false, true] {
        for asked in [&[Act::SmallFms(2)][..], &[Act::SmallFms(5), Act::Enter]] {
            let mut flown = Flown::knowing(&["A", "B", "C"]);
            flown.work(left, &[Act::FlightPlan]);
            for letter in [2, 3, 4] {
                flown.work(left, &[Act::SmallFms(letter), Act::Enter]);
            }
            assert_eq!(flown.points(), 3);
            // On the last of the three, a name that is known, and one that nobody knows.
            flown.work(left, &[Act::LargeFms(-1)]);
            flown.work(left, asked);
            assert_eq!(flown.left(), [true; 3]);
            flown.work(right, &[Act::FlightPlan, Act::PushFms, Act::LargeFms(3)]);
            let taken = take_out.map(|act| Hand { on: right, act });
            let sure = [Act::Enter, Act::Enter].map(|act| Hand { on: left, act });
            if is_at_once {
                flown.hands(&[&taken[..], &sure].concat());
            } else {
                flown.hands(&taken);
                assert_eq!(flown.left(), [true; 3]);
                flown.hands(&sure);
            }
            assert_eq!((flown.left(), flown.points()), ([true, true, false], 2));
        }
    }
}

/// On the page the menu needs no cursor, and what it asks does not either.
///
/// [2: FPL-203]
#[test]
fn on_the_page_the_menu_works_without_a_cursor() {
    let mut flown = Flown::new();
    let on = Display::MultiFunction;
    flown.work(on, &[Act::FlightPlan, Act::PushFms]);
    flown.work(on, &ENTER_B);
    flown.work(on, &[Act::PushFms, Act::Menu, TO_DELETE, Act::Enter]);
    assert_eq!((flown.right(), flown.points()), ([true, false, true], 1));
    // A push of the knob takes it away and brings no cursor.
    flown.work(on, &[Act::PushFms]);
    assert_eq!(flown.right(), [true, false, false]);
    // Either ring goes to the other answer, and not to another page.
    for ring in [Act::LargeFms(1), Act::SmallFms(1)] {
        flown.work(on, &[Act::Menu, TO_DELETE, Act::Enter, ring]);
        assert_eq!(flown.right(), [true, false, true]);
        flown.work(on, &[Act::Enter]);
        assert_eq!((flown.right(), flown.points()), ([true, false, false], 1));
    }
    flown.work(on, &[Act::Menu, TO_DELETE, Act::Enter, Act::Enter]);
    assert_eq!((flown.right(), flown.points()), ([true, false, false], 0));
    // Of the plan nothing is left to be done.
    flown.work(on, &[Act::Menu]);
    let shown = flown.deck.multi_function_display().unwrap().unit.shown();
    let menu = shown.menu.unwrap();
    let available = menu.options().filter(|option| option.is_available);
    assert!(available.map(|option| option.label).eq(["Cancel VNV"]));
}

/// [2: FPL-203] [2: FPL-153]
#[test]
fn on_the_flight_display_the_window_has_the_menu() {
    let mut flown = Flown::new();
    let on = Display::Flight;
    let menu = |flown: &Flown| {
        let shown = flown.deck.flight_display().unwrap().unit.shown();
        (
            shown.plan().and_then(|plan| plan.menu).is_some(),
            shown.references().is_some(),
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
        let remove = [Act::LargeFms(-9), Act::LargeFms(1), Act::Clear];
        for unconfirmed in [&remove[..], &[Act::SmallFms(3)]] {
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

/// Whether the page of the multi-function display says that the plan was changed.
fn is_told(flown: &Flown) -> bool {
    let shown = flown.deck.multi_function_display().unwrap().unit.shown();
    let window = shown.plan.and_then(|plan| plan.window);
    window == Some(PlanWindow::Modified)
}

/// It is told whatever was going on there, and the key that confirms leads back to the page.
///
/// [2: FPL-090]
#[test]
fn the_page_says_when_the_flight_display_has_changed_the_plan() {
    let (left, right) = (Display::Flight, Display::MultiFunction);
    let clear = [
        Act::LargeFms(-9),
        Act::LargeFms(1),
        Act::Clear,
        Act::ClearReleased,
        Act::Enter,
    ];
    let mut flown = Flown::new();
    flown.work(right, &[Act::FlightPlan]);
    flown.work(left, &[Act::FlightPlan]);
    // Nobody is at work on the page, and later that is no news.
    flown.work(left, &ENTER_B);
    assert_eq!((flown.points(), is_told(&flown)), (1, false));
    flown.work(right, &[Act::PushFms]);
    assert!(!is_told(&flown));
    // What it does itself is no news either, nor is a cursor that moves on the flight display.
    flown.work(right, &clear);
    flown.work(left, &[Act::LargeFms(-1), Act::LargeFms(1)]);
    assert_eq!((flown.points(), is_told(&flown)), (0, false));

    // An entry, a menu, only the cursor, and what the menu asks without one.
    for (at_work, change, points) in [
        (&[Act::SmallFms(3)][..], &ENTER_B[..], 1),
        (&[Act::Menu], &clear, 0),
        (&[], &ENTER_B, 1),
        (&[Act::PushFms, Act::Menu, TO_DELETE, Act::Enter], &clear, 0),
    ] {
        flown.work(right, at_work);
        flown.work(left, change);
        assert_eq!((flown.points(), is_told(&flown)), (points, true));
        let shown = flown.deck.multi_function_display().unwrap().unit.shown();
        assert_eq!(shown.menu, None);
        // The knob does nothing until it is closed, and then it does not come back.
        flown.work(right, &[Act::LargeFms(1), Act::SmallFms(1)]);
        assert!(is_told(&flown));
        flown.work(right, &[Act::Enter]);
        assert_eq!((flown.points(), flown.right()[2]), (points, false));
    }
}

/// Both displays change it in one step. The page hears of the other one before it makes its own change.
///
/// [2: FPL-090 limit]
#[test]
fn a_change_in_the_same_step_is_told_too() {
    let (left, right) = (Display::Flight, Display::MultiFunction);
    let mut flown = Flown::new();
    flown.work(left, &[Act::FlightPlan]);
    flown.work(left, &ENTER_B);
    flown.work(left, &[Act::LargeFms(-9), Act::LargeFms(1), Act::Clear]);
    flown.work(right, &[Act::FlightPlan, Act::PushFms]);
    assert!(!is_told(&flown));
    flown.now = flown.now.after(STEP);
    let mut hands = Vec::from([Hand {
        on: left,
        act: Act::Enter,
    }]);
    hands.extend(ENTER_B.map(|act| Hand { on: right, act }));
    let handed = HandedOver::new(Events::new().last(), &Readings::NONE);
    flown
        .deck
        .step(flown.now, handed, &hands, &EmptyNavDb)
        .unwrap();
    assert_eq!((flown.points(), is_told(&flown)), (0, true));
}

/// The page has to have its cursor on a leg. The other display flies the same one then, and is told of no
/// change of the plan.
///
/// [2: FPL-041]
#[test]
fn a_leg_is_activated_on_either_display() {
    let (left, right) = (Display::Flight, Display::MultiFunction);
    let clear = [
        Act::LargeFms(-9),
        Act::LargeFms(1),
        Act::Clear,
        Act::ClearReleased,
        Act::Enter,
    ];
    let mut flown = Flown::new();
    let is_active = |flown: &Flown| flown.deck.navigation().active_place() == Some(0);
    flown.work(left, &[Act::FlightPlan]);
    flown.work(right, &[Act::FlightPlan]);
    flown.work(left, &ENTER_B);
    // Without a cursor the menu does not offer it.
    flown.work(right, &[Act::Menu, TO_DELETE, Act::Enter]);
    let shown = flown.deck.multi_function_display().unwrap().unit.shown();
    let asked = shown.plan.and_then(|plan| plan.window);
    let what = PlanQuestion::Chosen(PlanOption::Delete);
    assert_eq!(asked, Some(PlanWindow::Question { what, is_yes: true }));
    flown.work(right, &[Act::PushFms, Act::PushFms]);

    flown.work(left, &[Act::LargeFms(-9), Act::LargeFms(1)]);
    flown.work(left, &[Act::Menu, Act::Enter]);
    assert!(!is_active(&flown));
    flown.work(left, &[Act::Enter]);
    assert_eq!((is_active(&flown), is_told(&flown)), (true, false));
    flown.work(left, &clear);
    flown.work(left, &ENTER_B);
    flown.work(right, &[Act::Enter]);
    assert!(!is_active(&flown));
    flown.work(right, &[Act::LargeFms(-9), Act::LargeFms(1)]);
    flown.work(right, &[Act::Menu, Act::Enter, Act::Enter]);
    assert!(is_active(&flown));
}

/// Without an active leg the first one of the way back becomes active, and with one the leg behind it.
///
/// [2: FPL-199] [2: FPL-220]
#[test]
fn a_plan_that_is_turned_round_becomes_active() {
    let mut points = UserPoints::default();
    assert!(points.make(name("B"), LatLon::new(1.0, 0.0)));
    let mut deck = Box::<Deck>::default();
    deck.take_user_points(&points);
    let mut flown = Flown {
        deck,
        now: Time::START,
    };
    let on = Display::MultiFunction;
    flown.work(on, &[Act::FlightPlan, Act::PushFms]);
    flown.work(on, &ENTER_B);
    assert_eq!(flown.deck.navigation().active(), None);
    // The one behind `Delete Flight Plan` turns the plan round.
    flown.work(on, &[Act::PushFms, Act::Menu, TO_DELETE, Act::LargeFms(1)]);
    flown.work(on, &[Act::Enter, Act::Enter]);
    assert_eq!(flown.deck.navigation().active_place(), Some(0));
}

/// The second point that is entered makes the leg to it active. The third leaves that as it is, and so does one
/// that is entered before the first.
///
/// [2: FPL-221]
#[test]
fn the_second_point_that_is_entered_makes_the_leg_active() {
    for on in [Display::Flight, Display::MultiFunction] {
        let mut flown = Flown::knowing(&["B", "C", "D"]);
        let active = |flown: &Flown| {
            let active = flown.deck.navigation().active()?;
            Some(active.leg().point()?.ident)
        };
        flown.work(on, &[Act::FlightPlan]);
        if on == Display::MultiFunction {
            flown.work(on, &[Act::PushFms]);
        }
        flown.work(on, &ENTER_B);
        assert_eq!((flown.points(), active(&flown)), (1, None));
        flown.work(on, &[Act::SmallFms(4), Act::Enter]);
        assert_eq!((flown.points(), active(&flown)), (2, Some(name("C"))));
        assert!(!is_told(&flown));
        flown.work(on, &[Act::SmallFms(5), Act::Enter]);
        assert_eq!((flown.points(), active(&flown)), (3, Some(name("C"))));
        flown.work(on, &[Act::LargeFms(-9), Act::LargeFms(1)]);
        flown.work(on, &[Act::SmallFms(5), Act::Enter]);
        assert_eq!((flown.points(), active(&flown)), (4, Some(name("C"))));
    }
}
