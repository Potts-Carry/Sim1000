// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page with one stored plan, on which that is made and changed.

use std::{format, vec};

use super::*;
use crate::catalogue_page::StoredPage;
use crate::plan_list::Point;
use crate::stored_plans::StoredFault;
use crate::user_points::UserPoints;

const NEW: Act = Act::Softkey(4);
const NEW_POINT: Act = Act::Softkey(4);
const EDIT: Act = Act::Softkey(7);
const ACTIVATE: Act = Act::Softkey(10);

/// Where the cursor stands on the page.
#[derive(Debug, PartialEq, Eq)]
enum Stood {
    Number,
    Name,
    Line(usize),
}

/// Clicks of the small ring from a blank to these letters.
const A: i8 = 1;
const B: i8 = 2;

impl Flight {
    fn stored_page(&self) -> StoredPage {
        self.right().stored.unwrap()
    }

    fn stands(&self) -> Stood {
        let list = self.right().plan.unwrap();
        match (list.on_name, list.cursor) {
            (Some(_), _) => Stood::Name,
            (None, Some(cursor)) => Stood::Line(cursor.line),
            (None, None) => Stood::Number,
        }
    }

    fn title(&self) -> &'static str {
        self.right().title
    }

    /// The points on the page, and what stands beside each.
    fn points(&self) -> Vec<Point> {
        let lines = self.right().plan.unwrap().lines;
        let points = lines.into_iter().filter_map(|line| match line? {
            Line::Point(point) => Some(point),
            _ => None,
        });
        points.collect()
    }

    fn idents(&self) -> Vec<String> {
        let points = self.points().into_iter();
        points
            .map(|point| point.ident.unwrap().as_str().to_owned())
            .collect()
    }

    /// What is stored at this place, by the names of its points.
    fn lies(&self, place: usize) -> Vec<String> {
        let plan = self.stored.on_the_shelf(place);
        let legs = plan.legs.items().iter();
        legs.map(|leg| leg.point.ident.as_str().to_owned())
            .collect()
    }

    /// Enters the waypoint of the crew that so many clicks lead to.
    fn enter(&mut self, letter: i8) {
        self.set_up(&[Act::SmallFms(1), Act::SmallFms(letter), Act::Enter]);
        assert_eq!(self.window(OTHER_SIDE), None);
    }

    /// The crew has a waypoint A, and B a degree to the north of it.
    fn with_own(mut self) -> Self {
        let mut points = UserPoints::default();
        for (name, north) in [("A", 1.0), ("B", 2.0)] {
            assert!(points.make(Ident::new(name).unwrap(), LatLon::new(north, 0.0)));
        }
        self.deck.take_user_points(&points);
        self
    }
}

/// A blank plan opens at the first empty place, and is stored with its first point.
///
/// [2: FPL-083]
#[test]
fn a_new_plan_is_made_at_the_first_empty_place() {
    let ways: [&dyn Fn(&mut Flight); 4] = [
        &|flight| flight.set_up(&[NEW]),
        // Without a cursor, and on an empty line, which is not the first of them.
        &|flight| flight.set_up(&[Act::Enter]),
        &|flight| flight.set_up(&[Act::PushFms, Act::LargeFms(7), Act::Enter]),
        &|flight| assert!(flight.choose(OTHER_SIDE, "Create New Flight Plan")),
    ];
    for open in ways {
        let mut flight = with_three().with_own();
        flight.stored.delete(1).unwrap();
        flight.step();
        open(&mut flight);
        assert_eq!(flight.title(), "Stored Flight Plan");
        assert_eq!(flight.stored_page().number, 2);
        assert_eq!(flight.stands(), Stood::Number);
        assert_eq!(flight.right().catalogue, None);
        assert!(flight.points().is_empty());
        assert_eq!(flight.stored.used(), 2);
        flight.enter(A);
        assert_eq!(
            (flight.lies(1), flight.stored.used()),
            (vec!["A".to_owned()], 3)
        );
        flight.enter(B);
        assert_eq!(flight.lies(1), ["A", "B"]);
        assert_eq!(flight.idents(), ["A", "B"]);
        // Nobody flies it: the active plan and its leg are what they were.
        let active = flight.deck.navigation();
        assert_eq!(active.plan().legs().len(), 4);
        assert!(active.active().is_none());
        assert!(
            flight
                .points()
                .iter()
                .all(|point| point.stands != Stands::Active)
        );
        // A push leads back to the list, with the cursor on it.
        flight.set_up(&[Act::PushFms]);
        assert_eq!(flight.title(), "Flight Plan Catalog");
        assert_eq!(flight.catalogue().cursor, Some(1));
        assert_eq!(flight.listed()[1], ["A", "B"]);
        assert_eq!(flight.right().plan, None);
    }
}

/// The first line of a list without airports is the fourth, below the headings and the room for the origin. The ring
/// goes from the number of the plan over its name to its lines and back, and what is confirmed there is stored at once.
///
/// [2: FPL-235]
#[test]
fn the_ring_goes_down_from_the_number_and_a_blank_plan_takes_no_place() {
    let mut flight = with_three().with_own();
    // The third answer opens the plan.
    flight.set_up(&[Act::PushFms, Act::Enter]);
    for (clicks, answer) in [(1, Answer::Cancel), (1, Answer::Edit), (1, Answer::Edit)] {
        flight.set_up(&[Act::LargeFms(clicks)]);
        let asked = Some((CatalogueQuestion::ActivateOrEdit, answer));
        assert_eq!(flight.asks(), asked);
    }
    flight.set_up(&[Act::Enter]);
    assert_eq!(flight.stands(), Stood::Number);
    let down = [Stood::Name, Stood::Line(3), Stood::Line(4), Stood::Line(5)];
    for at in down.into_iter().chain([Stood::Line(5)]) {
        flight.set_up(&[Act::LargeFms(1)]);
        assert_eq!(flight.stands(), at);
    }
    for at in [Stood::Line(4), Stood::Line(3), Stood::Name, Stood::Number] {
        flight.set_up(&[Act::LargeFms(-1)]);
        assert_eq!(flight.stands(), at);
    }
    flight.set_up(&[Act::PushFms]);
    assert_eq!(flight.title(), "Flight Plan Catalog");

    flight.set_up(&[NEW, Act::PushFms]);
    assert_eq!(flight.stored.used(), 3);
    flight.set_up(&[NEW]);
    flight.enter(A);
    assert_eq!(flight.stored.used(), 4);
    // With its last point the place is free again, and with a new one it is taken again.
    flight.set_up(&[Act::LargeFms(-1), Act::Clear, Act::ClearReleased]);
    assert_eq!(flight.stored.used(), 4);
    flight.set_up(&[Act::Enter]);
    assert_eq!((flight.stored.used(), flight.idents().len()), (3, 0));
    flight.enter(B);
    assert_eq!(
        (flight.stored.used(), flight.lies(3)),
        (4, vec!["B".to_owned()])
    );
}

/// [2: FPL-093]
#[test]
fn a_stored_plan_is_opened_and_changed() {
    let ways: [&dyn Fn(&mut Flight); 3] = [
        &|flight| flight.set_up(&[EDIT]),
        &|flight| flight.set_up(&[Act::Enter, Act::LargeFms(2), Act::Enter]),
        &|flight| assert!(flight.choose(OTHER_SIDE, "Edit Flight Plan")),
    ];
    for open in ways {
        let mut flight = with_three().with_own();
        flight.set_up(&[Act::PushFms, Act::LargeFms(1)]);
        open(&mut flight);
        assert_eq!(flight.title(), "Stored Flight Plan");
        assert_eq!(flight.stored_page().number, 2);
        assert_eq!(ends(&flight.right().plan.unwrap().name), ["C", "D"]);
        let points = flight.points();
        assert_eq!(flight.idents(), ["C", "D"]);
        assert_eq!(points[0].distance_nm, None);
        assert!((points[1].distance_nm.unwrap().either() - 60.0).abs() < 0.5);
        // A new point goes before the one at the cursor.
        flight.set_up(&[Act::LargeFms(3)]);
        assert!(!flight.stored_page().is_lit);
        assert_eq!(flight.stands(), Stood::Line(4));
        flight.enter(A);
        assert_eq!(flight.lies(1), ["C", "A", "D"]);
        // The softkey opens the entry too.
        flight.set_up(&[NEW_POINT]);
        assert!(matches!(
            flight.window(OTHER_SIDE),
            Some(PlanWindow::Entry { .. })
        ));
        flight.set_up(&[Act::SmallFms(B), Act::Enter]);
        assert_eq!(flight.lies(1), ["C", "A", "B", "D"]);
        // The other plans and the active one stay as they are.
        assert_eq!([flight.lies(0), flight.lies(2)], [["A", "B"], ["E", "F"]]);
        assert_eq!(flight.deck.navigation().plan().legs().len(), 4);
    }
}

/// [2: FPL-098]
#[test]
fn a_point_is_taken_out_of_a_stored_plan_once_that_is_confirmed() {
    let mut flight = with_three();
    flight.set_up(&[Act::PushFms, EDIT]);
    // On the number of the plan there is no point.
    flight.set_up(&[Act::Clear, Act::ClearReleased]);
    assert_eq!(flight.window(OTHER_SIDE), None);
    flight.set_up(&[Act::LargeFms(3), Act::Clear, Act::ClearReleased]);
    let asks = |is_yes| {
        let what = PlanQuestion::Remove(Ident::new("B").unwrap());
        Some(PlanWindow::Question { what, is_yes })
    };
    assert_eq!(flight.window(OTHER_SIDE), asks(true));
    flight.set_up(&[Act::LargeFms(1), Act::Enter]);
    assert_eq!(flight.lies(0), ["A", "B"]);
    for refuse in [Act::Clear, Act::PushFms] {
        flight.set_up(&[Act::Clear, Act::ClearReleased]);
        assert_eq!(flight.window(OTHER_SIDE), asks(true));
        flight.set_up(&[refuse, Act::ClearReleased]);
        assert_eq!(flight.lies(0), ["A", "B"]);
    }
    assert_eq!(flight.title(), "Flight Plan Catalog");
    flight.set_up(&[
        EDIT,
        Act::LargeFms(3),
        Act::Clear,
        Act::ClearReleased,
        Act::Enter,
    ]);
    assert_eq!(flight.lies(0), ["A"]);
}

/// [2: FPL-086 limit] [2: FPL-087 limit]
#[test]
fn a_stored_plan_with_a_hundred_points_takes_no_more() {
    let mut flight = with_three().with_own();
    let names: Vec<_> = (0..LEGS).map(|number| format!("P{number}")).collect();
    let points: Vec<_> = names.iter().map(String::as_str).collect();
    flight.stored.keep(&through(&points)).unwrap();
    flight.set_up(&[Act::PushFms, Act::LargeFms(3), EDIT]);
    flight.set_up(&[NEW_POINT, Act::SmallFms(A), Act::Enter]);
    let full = Some(PlanWindow::Fault(PlanFault::Full));
    assert_eq!(flight.window(OTHER_SIDE), full);
    assert_eq!(flight.lies(3).len(), LEGS);
}

/// [2: FPL-083 limit]
#[test]
fn a_full_memory_has_no_place_for_a_new_plan() {
    let mut flight = with_three().with_own();
    while flight.stored.copy(0).is_ok() {}
    flight.step();
    flight.set_up(&[NEW]);
    assert_eq!(flight.title(), "Flight Plan Catalog");
    assert_eq!(flight.catalogue().fault, Some(StoredFault::Full));
    // The other display takes the last place while a blank plan is open for it.
    flight.stored.delete(98).unwrap();
    flight.set_up(&[Act::Enter, NEW]);
    assert_eq!(flight.stored_page().number, 99);
    flight.work(&[Act::FlightPlan]);
    assert!(flight.choose(Display::Flight, "Store Flight Plan"));
    flight.work(&[Act::Enter]);
    flight.set_up(&[NEW_POINT, Act::SmallFms(A), Act::Enter]);
    let full = Some(PlanWindow::Fault(PlanFault::NoFreePlace));
    assert_eq!(flight.window(OTHER_SIDE), full);
    // Its airports are not among the points.
    assert_eq!(flight.lies(98), ["ONE", "TWO"]);
    assert!(flight.points().is_empty());
}

/// The other display stores its plan at the place for which a blank one is open. Nothing is written over.
///
/// [2: FPL-083 limit]
#[test]
fn a_new_plan_whose_place_is_taken_meanwhile_goes_to_the_next() {
    let mut flight = with_three().with_own();
    flight.set_up(&[NEW]);
    assert_eq!(flight.stored_page().number, 4);
    flight.work(&[Act::FlightPlan]);
    assert!(flight.choose(Display::Flight, "Store Flight Plan"));
    flight.work(&[Act::Enter]);
    flight.enter(A);
    assert_eq!(flight.stored_page().number, 5);
    assert_eq!(flight.lies(3), ["ONE", "TWO"]);
    assert_eq!(flight.lies(4), ["A"]);
    flight.set_up(&[Act::PushFms]);
    assert_eq!(flight.catalogue().cursor, Some(4));
}

/// The keys that load a procedure do nothing yet.
#[test]
fn the_softkeys_are_those_of_the_page_and_one_flies_the_plan() {
    let mut flight = with_three();
    flight.set_up(&[Act::PushFms, Act::LargeFms(1), EDIT]);
    let keys = flight.right().softkeys;
    let labels = [3, 4, 6, 7, 8, 10, 12].map(|slot: usize| keys[slot - 1].unwrap().label);
    let named = [
        "Map Opt",
        "New WPT",
        "LD DP",
        "LD STAR",
        "LD APR",
        "Activate",
        "Checklist",
    ];
    assert_eq!(labels, named);
    let answers = [
        ([Act::LargeFms(1), Act::Enter], 4),
        ([Act::Clear, Act::ClearReleased], 4),
        ([Act::LargeFms(-1), Act::Enter], 2),
    ];
    for (answer, plan) in answers {
        flight.set_up(&[ACTIVATE]);
        let asked = Some((CatalogueQuestion::Activate, Answer::Ok));
        assert_eq!(flight.stored_page().question, asked);
        flight.set_up(&answer);
        assert_eq!(flight.stored_page().question, None);
        assert_eq!(flight.deck.navigation().plan().legs().len(), plan);
    }
    assert_eq!(flight.goal(), "D");
    assert_eq!(flight.title(), "Stored Flight Plan");
    // A blank one cannot be flown.
    flight.set_up(&[Act::PushFms, NEW, ACTIVATE]);
    assert_eq!(flight.stored_page().question, None);
    assert_eq!(flight.right().softkeys[9].unwrap().look, Look::Subdued);
}

/// The flight can be taken back to a deck that had another plan open, or the same before it was changed.
#[test]
fn a_deck_that_is_taken_back_does_not_go_on_with_another_plan() {
    let mut flight = with_three().with_own();
    flight.set_up(&[Act::PushFms, EDIT, Act::LargeFms(2)]);
    let mut before = Box::<Deck>::default();
    before.copy_from(&flight.deck);
    flight.enter(B);
    flight.deck.copy_from(&before);
    flight.step();
    assert_eq!(flight.window(OTHER_SIDE), Some(PlanWindow::Modified));
    assert_eq!(flight.idents(), ["B", "A", "B"]);
    // Now another one is open there.
    flight.set_up(&[Act::PushFms]);
    flight.set_up(&[Act::LargeFms(1), EDIT]);
    flight.deck.copy_from(&before);
    flight.set_up(&[Act::SmallFms(1)]);
    assert_eq!(flight.title(), "Flight Plan Catalog");
    assert_eq!(flight.catalogue().cursor, Some(0));
    assert_eq!([flight.lies(1), flight.lies(2)], [["C", "D"], ["E", "F"]]);
}

/// The legs of a stored plan are none of the active one, so its waypoint is selected and not its leg.
#[test]
fn the_direct_course_goes_to_the_waypoint_at_the_cursor() {
    let mut flight = with_three();
    flight.set_up(&[Act::PushFms, EDIT, Act::LargeFms(3)]);
    flight.set_up(&[Act::DirectTo, Act::Enter, Act::Enter]);
    assert_eq!(flight.goal(), "B");
    assert_eq!(flight.title(), "Stored Flight Plan");
    assert_eq!(flight.lies(0), ["A", "B"]);
    assert_eq!(flight.deck.navigation().plan().legs().len(), 4);
}

/// The key of the flight plan and the key that is held leave the page as every other.
#[test]
fn the_page_closes_with_another_one() {
    let mut flight = with_three();
    flight.set_up(&[Act::PushFms, EDIT, Act::LargeFms(2)]);
    flight.set_up(&[Act::FlightPlan]);
    assert_eq!(flight.right().stored, None);
    flight.open_catalogue();
    assert_eq!(flight.catalogue().cursor, None);
    flight.set_up(&[Act::PushFms, EDIT, Act::LargeFms(2), Act::Clear]);
    for _ in 0..200 {
        flight.step();
    }
    assert_eq!(flight.title(), "Navigation Map");
    assert_eq!((flight.right().stored, flight.right().plan), (None, None));
    assert_eq!(flight.stored.used(), 3);
}
