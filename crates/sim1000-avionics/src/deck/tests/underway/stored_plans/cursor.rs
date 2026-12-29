// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Where the cursor stands on the page with one stored plan, and what the keys do from there.

use super::changed::{A, ACTIVATE, B, EDIT, NEW, NEW_POINT, Stood};
use super::*;
use crate::flight_plan::Variation;
use crate::submenu::{List, Submenu};

/// Clicks of the large ring from the number of a plan to its second point.
const TO_THE_SECOND: Act = Act::LargeFms(3);

/// The page with the plan at this place, counted from none.
fn opened(place: i8) -> Flight {
    let mut flight = with_three().with_own();
    flight.set_up(&[Act::PushFms, Act::LargeFms(place), EDIT]);
    assert_eq!(flight.title(), "Stored Flight Plan");
    flight
}

impl Flight {
    /// Whether the number of the plan is lit at any time while a cursor there would flash once.
    fn has_lit_number(&mut self) -> bool {
        (0..100).any(|_| {
            self.step();
            self.stored_page().is_lit
        })
    }

    /// The lists of waypoints over an entry on the page.
    fn lists(&self) -> Submenu {
        match self.window(OTHER_SIDE) {
            Some(PlanWindow::Entry { lists, .. }) => lists.unwrap(),
            other => panic!("{other:?}"),
        }
    }

    fn look(&self, label: &str) -> Look {
        let mut keys = self.right().softkeys.into_iter().flatten();
        keys.find(|key| key.label == label).unwrap().look
    }
}

/// Whatever is open there: the first push takes the cursor away with it, and the next one leads back to the list. A
/// ring goes on from the number then.
///
/// [2: FPL-235]
#[test]
fn the_first_push_takes_the_cursor_away_and_the_next_one_leaves_the_page() {
    let at_work: [&[Act]; 7] = [
        &[],
        &[Act::LargeFms(1)],
        &[TO_THE_SECOND],
        // A comment, a waypoint, the lists of them, and the question whether to take one out.
        &[Act::LargeFms(1), Act::SmallFms(2)],
        &[TO_THE_SECOND, Act::SmallFms(2)],
        &[TO_THE_SECOND, Act::SmallFms(-1)],
        &[TO_THE_SECOND, Act::Clear, Act::ClearReleased],
    ];
    for acts in at_work {
        let mut flight = opened(1);
        assert!(flight.has_lit_number());
        flight.set_up(acts);
        flight.set_up(&[Act::PushFms]);
        assert_eq!(flight.title(), "Stored Flight Plan", "{acts:?}");
        assert_eq!(flight.window(OTHER_SIDE), None);
        assert_eq!(flight.stands(), Stood::Number);
        assert!(!flight.has_lit_number(), "{acts:?}");
        // Neither of these keys has anything at a cursor, and the plan can still be flown.
        flight.set_up(&[Act::Enter, Act::Clear, Act::ClearReleased]);
        assert_eq!(flight.window(OTHER_SIDE), None);
        assert_eq!(flight.look("Activate"), Look::Plain);

        flight.set_up(&[Act::LargeFms(1)]);
        assert_eq!(flight.stands(), Stood::Name);
        flight.set_up(&[Act::LargeFms(-1)]);
        assert_eq!(flight.stands(), Stood::Number);
        assert!(flight.has_lit_number());
        flight.set_up(&[Act::PushFms, Act::LargeFms(-1)]);
        assert!(flight.has_lit_number());
        flight.set_up(&[Act::PushFms]);
        assert_eq!(flight.title(), "Stored Flight Plan");
        flight.set_up(&[Act::PushFms]);
        assert_eq!(flight.title(), "Flight Plan Catalog");
        assert_eq!(flight.catalogue().cursor, Some(1));
        assert_eq!(flight.lies(1), ["C", "D"]);
        assert_eq!(flight.stored.used(), 3);
    }
}

/// [2: FPL-235 normal]
#[test]
fn a_new_point_goes_before_the_first_one_unless_the_cursor_is_in_the_list() {
    let first = ["B", "C", "D"];
    let ways: [(&[Act], [&str; 3]); 5] = [
        (&[], first),
        (&[Act::LargeFms(1)], first),
        (&[Act::PushFms], first),
        (&[TO_THE_SECOND, Act::PushFms], first),
        (&[TO_THE_SECOND], ["C", "B", "D"]),
    ];
    for (to, points) in ways {
        let mut flight = opened(1);
        flight.set_up(to);
        flight.set_up(&[NEW_POINT, Act::SmallFms(B), Act::Enter]);
        assert_eq!(flight.lies(1), points, "{to:?}");
    }
}

/// The other display stores its plan at the place for which the blank one is open. That is not the one on the page.
///
/// [2: FPL-235 limit]
#[test]
fn a_blank_plan_cannot_be_flown_whatever_lies_at_its_place() {
    let mut flight = with_three().with_own();
    flight.set_up(&[NEW]);
    assert_eq!(flight.look("Activate"), Look::Subdued);
    flight.work(&[Act::FlightPlan]);
    assert!(flight.choose(Display::Flight, "Store Flight Plan"));
    flight.work(&[Act::Enter]);
    assert_eq!(flight.stored.used(), 4);
    assert_eq!(flight.look("Activate"), Look::Subdued);
    flight.set_up(&[ACTIVATE]);
    assert_eq!(flight.stored_page().question, None);
    flight.set_up(&[Act::Enter]);
    assert_eq!(flight.active_plan(), ["AAAA", "ONE", "TWO", "BBBB"]);
    // With a point it is the plan at the next place.
    flight.enter(A);
    assert_eq!(flight.look("Activate"), Look::Plain);
    flight.set_up(&[ACTIVATE, Act::Enter]);
    assert_eq!(flight.active_plan(), ["A"]);
    // Without one it is blank again.
    flight.set_up(&[Act::LargeFms(-1), Act::Clear, Act::ClearReleased]);
    flight.set_up(&[Act::Enter]);
    assert_eq!(flight.look("Activate"), Look::Subdued);
}

/// Back in the list the cursor is on the place for which the blank plan was open, and what lies there now is told.
#[test]
fn the_list_tells_of_the_plan_that_took_the_place_of_a_blank_one() {
    let mut flight = with_three();
    flight.set_up(&[NEW]);
    flight.stored.keep(&through(&["X", "Y"])).unwrap();
    flight.step();
    flight.set_up(&[Act::PushFms, Act::PushFms]);
    let page = flight.catalogue();
    assert_eq!(page.cursor, Some(3));
    let [from, to] = page.info.unwrap().ends.map(Option::unwrap);
    assert_eq!((from.as_str(), to.as_str()), ("X", "Y"));
}

/// [2: FPL-227]
#[test]
fn the_list_of_the_flight_plan_has_the_points_of_the_active_one() {
    let mut flight = opened(0);
    let list = |flight: &Flight| {
        let lists = flight.lists();
        assert_eq!(lists.list, List::Plan);
        let idents = lists.lines.iter().flatten();
        let idents = idents.map(|ident| ident.as_str().to_owned());
        idents.collect::<Vec<_>>()
    };
    flight.set_up(&[NEW_POINT, Act::SmallFms(-1)]);
    assert!(list(&flight).is_empty(), "no leg is flown");
    flight.activate(1);
    flight.set_up(&[Act::PushFms, NEW_POINT, Act::SmallFms(-1)]);
    assert_eq!(list(&flight), ["AAAA", "ONE", "TWO", "BBBB"]);
    flight.set_up(&[Act::LargeFms(3), Act::Enter]);
    assert_eq!(flight.lies(0), ["TWO", "A", "B"]);
    assert_eq!(flight.deck.navigation().active_place(), Some(1));
}

/// The leg that is highlighted in the list of the active plan is flown within that, and no leg of the page is taken
/// for it. Both plans were stored, so that their legs have the same numbers.
#[test]
fn the_direct_course_goes_to_the_leg_in_the_list_of_the_active_plan() {
    let mut flight = opened(1);
    flight.set_up(&[ACTIVATE, Act::Enter, Act::PushFms, Act::PushFms]);
    assert_eq!(flight.active_plan(), ["C", "D"]);
    flight.set_up(&[Act::LargeFms(-1), EDIT, NEW_POINT, Act::SmallFms(-1)]);
    flight.set_up(&[Act::LargeFms(2)]);
    let lists = flight.lists();
    assert_eq!((lists.selected, lists.all), (Some(1), 2));
    flight.set_up(&[Act::DirectTo, Act::Enter, Act::Enter]);
    let navigation = flight.deck.navigation();
    assert_eq!((flight.goal(), navigation.active_place()), ("D", Some(1)));
    assert!(navigation.active().unwrap().direct().is_some());
    assert_eq!(flight.lies(0), ["A", "B"]);
}

/// What was entered does not come back when the question is refused.
#[test]
fn the_key_that_flies_the_plan_drops_what_was_being_entered() {
    let mut flight = opened(0);
    flight.set_up(&[TO_THE_SECOND, Act::SmallFms(2)]);
    assert!(flight.window(OTHER_SIDE).is_some());
    flight.set_up(&[ACTIVATE]);
    assert!(flight.stored_page().question.is_some());
    assert_eq!(flight.window(OTHER_SIDE), None);
    flight.set_up(&[Act::Clear, Act::ClearReleased]);
    assert_eq!(flight.stored_page().question, None);
    assert_eq!(flight.window(OTHER_SIDE), None);
    assert_eq!(flight.lies(0), ["A", "B"]);
}

/// Ten degrees to the east of true north, so that a course to the north is one of 350 degrees.
#[test]
fn the_courses_are_counted_from_magnetic_north() {
    let mut flight = with_three();
    flight.deck.set_variation(Variation(|_| Some(10.0)));
    flight.set_up(&[Act::PushFms, EDIT]);
    let courses: Vec<_> = flight.points().iter().map(|point| point.course).collect();
    assert_eq!(courses, [None, Some(350)]);
}

/// Those for the map and for a card.
#[test]
fn the_keys_that_do_nothing_yet_are_subdued() {
    let mut flight = with_three();
    flight.set_up(&[Act::PushFms]);
    for label in ["Map Opt", "Import", "Export"] {
        assert_eq!(flight.look(label), Look::Subdued, "{label}");
    }
    flight.set_up(&[EDIT]);
    assert_eq!(flight.look("Map Opt"), Look::Subdued);
    for label in ["LD DP", "LD STAR", "LD APR"] {
        assert_eq!(flight.look(label), Look::Plain, "{label}");
    }
}
