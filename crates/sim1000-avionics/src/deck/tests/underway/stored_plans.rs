// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The stored flight plans, worked by hand.

mod changed;
mod commented;
mod cursor;
mod flown;
mod left_and_right;
mod on_map;
mod own_points;
mod taken_back;

use super::*;
use crate::catalogue_page::{Answer, CataloguePage, CatalogueQuestion, LINES};
use crate::flight_display::PLAN_LINES;
use crate::plan_list::PlanList;
use crate::plan_work::{PlanFault, PlanOption, PlanQuestion, PlanWindow};
use crate::softkeys::levels::Look;
use crate::stored_plans::tests::{plan, through};
use crate::stored_plans::{PLANS, PlanComment, PlanName};

const DELETE: Act = Act::Softkey(9);

/// The names by which the list has a plan.
fn ends(name: &PlanName) -> [String; 2] {
    assert!(name.comment.is_empty());
    name.ends
        .map(|end| end.map_or(String::new(), |end| end.as_str().to_owned()))
}

impl Flight {
    /// Opens the page: the second of the group with the flight plans.
    fn open_catalogue(&mut self) {
        self.set_up(&[Act::FlightPlan, Act::SmallFms(2)]);
        assert_eq!(self.right().title, "Flight Plan Catalog");
    }

    fn catalogue(&self) -> CataloguePage {
        self.right().catalogue.unwrap()
    }

    /// The plans in the lines from the top, by their ends.
    fn listed(&self) -> Vec<[String; 2]> {
        let lines = self.catalogue().lines;
        lines.iter().flatten().map(ends).collect()
    }

    fn asks(&self) -> Option<(CatalogueQuestion, Answer)> {
        self.catalogue().question
    }

    /// Chooses this in the menu of the page on this display. False: it is not offered.
    pub(super) fn choose(&mut self, on: Display, label: &str) -> bool {
        self.work_on(on, &[Act::Menu]);
        for _ in 0..20 {
            let menu = match on {
                Display::Flight => self.left().menu,
                Display::MultiFunction => self.right().menu,
            };
            if menu.unwrap().chosen() == Some(label) {
                self.work_on(on, &[Act::Enter]);
                return true;
            }
            self.work_on(on, &[Act::SmallFms(1)]);
        }
        self.work_on(on, &[Act::Clear, Act::ClearReleased]);
        false
    }

    /// The window of the flight display.
    fn left(&self) -> &PlanList<PLAN_LINES> {
        self.deck
            .flight_display()
            .unwrap()
            .unit
            .shown()
            .plan()
            .unwrap()
    }

    /// What the window over the plan on this display says.
    pub(super) fn window(&self, on: Display) -> Option<PlanWindow> {
        match on {
            Display::Flight => self.left().window,
            Display::MultiFunction => self.right().plan.unwrap().window,
        }
    }
}

/// A flight from AAAA to BBBB with three plans in the memory, and the page open.
fn with_three() -> Flight {
    let mut flight = Flight::new(&[&corner]);
    for points in [["A", "B"], ["C", "D"], ["E", "F"]] {
        flight.stored.keep(&through(&points)).unwrap();
    }
    flight.open_catalogue();
    flight
}

const BOTH: [Display; 2] = Display::ALL;
const OTHER_SIDE: Display = Display::MultiFunction;

/// [2: FPL-056]
#[test]
fn the_page_has_the_places_the_list_and_what_there_is_to_tell_of_the_plan_at_the_cursor() {
    let mut flight = with_three();
    let page = flight.catalogue();
    assert_eq!((page.used, page.free), (3, 96));
    assert_eq!(flight.listed(), [["A", "B"], ["C", "D"], ["E", "F"]]);
    assert_eq!((page.cursor, page.info, page.above), (None, None, 0));
    flight.set_up(&[Act::PushFms, Act::SmallFms(1)]);
    let page = flight.catalogue();
    assert_eq!(page.cursor, Some(1));
    let info = page.info.unwrap();
    assert_eq!(
        info.ends.map(|end| end.unwrap().as_str().to_owned()),
        ["C", "D"]
    );
    // A degree to the north.
    assert!((info.nm.unwrap() - 60.0).abs() < 0.5, "{:?}", info.nm);
    // A place without a plan has nothing to tell.
    flight.set_up(&[Act::LargeFms(2)]);
    let page = flight.catalogue();
    assert_eq!((page.cursor, page.info), (Some(3), None));
}

/// Each of the 99 places has its line, of which twelve are in sight, and either ring goes from one to the next.
///
/// [2: FPL-232]
#[test]
fn the_list_calls_every_plan_by_its_comment_or_by_its_ends() {
    let mut flight = Flight::new(&[]);
    let mut written = plan(&[&corner]);
    written.rename(PlanComment::new("A COMMENT OF 25 CHARACTERS").unwrap_or_default());
    assert!(written.comment().is_empty(), "one letter too many");
    written.rename(PlanComment::new("A COMMENT OF 25 LETTERS X").unwrap());
    for stored in [&plan(&[&corner]), &written, &through(&["C", "D"])] {
        flight.stored.keep(stored).unwrap();
    }
    flight.stored.copy(2).unwrap();
    flight.stored.delete(2).unwrap();
    flight.open_catalogue();
    flight.set_up(&[Act::PushFms]);
    let told = |flight: &Flight| {
        let lines = flight.catalogue().lines.map(|line| {
            let name = line?;
            let ends = name.ends.map(|end| end.unwrap().as_str().to_owned());
            Some((name.comment.as_str().to_owned(), ends.concat()))
        });
        lines.to_vec()
    };
    let of = |comment: &str, ends: &str| Some((comment.to_owned(), ends.to_owned()));
    let mut wanted = Vec::from([
        of("", "AAAABBBB"),
        of("A COMMENT OF 25 LETTERS X", "AAAABBBB"),
        None,
        of("", "CD"),
    ]);
    wanted.resize(PLANS, None);
    assert_eq!(told(&flight), wanted[..LINES]);
    let mut above = 0;
    for place in 0..PLANS {
        let page = flight.catalogue();
        assert_eq!(page.cursor, Some(place));
        above = page.above;
        assert_eq!(told(&flight), wanted[above..above + LINES]);
        let rings = [Act::LargeFms(1), Act::SmallFms(1)];
        flight.set_up(&[rings[place % 2]]);
    }
    assert_eq!(flight.catalogue().cursor, Some(PLANS - 1));
    assert_eq!(above, PLANS - LINES);
    flight.set_up(&[Act::PushFms]);
    assert_eq!(flight.catalogue().cursor, None);
}

/// A push of the knob closes the window with the names of the pages, which would hide the end of the list.
#[test]
fn the_window_of_the_pages_goes_with_a_push() {
    let mut flight = with_three();
    assert!(flight.right().window.is_some());
    flight.set_up(&[Act::PushFms]);
    assert_eq!(flight.right().window, None);
}

/// As on every other page, it leads to the map when it is held, whatever its press has asked there.
#[test]
fn the_key_that_takes_back_is_held_on_the_list() {
    let mut flight = with_three();
    flight.set_up(&[Act::PushFms, Act::Clear]);
    assert!(flight.asks().is_some());
    for _ in 0..200 {
        flight.step();
    }
    assert_eq!(flight.right().title, "Navigation Map");
    assert_eq!(flight.stored.used(), 3);
}

/// The first click opens the window with the names of the pages, as in every group.
///
/// [2: FPL-212]
#[test]
fn the_page_comes_one_click_after_that_with_the_active_plan() {
    let mut flight = Flight::new(&[&corner]);
    flight.set_up(&[Act::FlightPlan, Act::SmallFms(1)]);
    assert_eq!(flight.right().title, "Active Flight Plan");
    flight.set_up(&[Act::SmallFms(1)]);
    assert_eq!(flight.right().title, "Flight Plan Catalog");
    flight.set_up(&[Act::SmallFms(-1)]);
    assert_eq!(flight.right().title, "Active Flight Plan");
}

/// [2: FPL-206 limit]
#[test]
fn the_cursor_stops_at_the_first_place_and_at_the_ninety_ninth() {
    let mut flight = with_three();
    flight.set_up(&[Act::PushFms, Act::SmallFms(-5)]);
    assert_eq!(flight.catalogue().cursor, Some(0));
    flight.set_up(&[Act::LargeFms(LINES as i8)]);
    let page = flight.catalogue();
    assert_eq!((page.cursor, page.above), (Some(LINES), 1));
    flight.set_up(&[Act::LargeFms(127)]);
    let page = flight.catalogue();
    assert_eq!((page.cursor, page.above), (Some(PLANS - 1), PLANS - LINES));
    // Pushed again, the knob turns the pages.
    flight.set_up(&[Act::PushFms, Act::SmallFms(-2)]);
    assert_eq!(flight.right().title, "Active Flight Plan");
    assert_eq!(flight.right().catalogue, None);
}

/// [2: FPL-213] [2: FPL-233 normal]
#[test]
fn either_display_stores_the_active_plan_at_the_first_free_place() {
    for on in BOTH {
        let mut flight = Flight::new(&[&corner]);
        flight.activate(1);
        flight.stored.keep(&through(&["A", "B"])).unwrap();
        flight.stored.keep(&through(&["C", "D"])).unwrap();
        flight.stored.delete(0).unwrap();
        flight.work_on(on, &[Act::FlightPlan]);
        let before = flight.deck.counted.plan.clone();
        assert!(flight.choose(on, "Store Flight Plan"));
        let asks = |is_yes| {
            let what = PlanQuestion::Chosen(PlanOption::Store);
            Some(PlanWindow::Question { what, is_yes })
        };
        assert_eq!(flight.window(on), asks(true));
        // `Cancel` and the key that takes back store nothing.
        flight.work_on(on, &[Act::SmallFms(1)]);
        assert_eq!(flight.window(on), asks(false));
        flight.work_on(on, &[Act::Enter]);
        assert_eq!((flight.window(on), flight.stored.used()), (None, 1));
        assert!(flight.choose(on, "Store Flight Plan"));
        flight.work_on(on, &[Act::Clear, Act::ClearReleased]);
        assert_eq!((flight.window(on), flight.stored.used()), (None, 1));

        assert!(flight.choose(on, "Store Flight Plan"));
        flight.work_on(on, &[Act::Enter]);
        assert_eq!((flight.window(on), flight.stored.used()), (None, 2));
        assert_eq!(ends(flight.stored.name(0).unwrap()), ["AAAA", "BBBB"]);
        assert_eq!(ends(flight.stored.name(1).unwrap()), ["C", "D"]);
        // It is flown on as it was.
        let plan = &flight.deck.counted.plan;
        assert_eq!(plan.navigation(), before.navigation());
        assert_eq!(plan.changes(), before.changes());
        // One press stores one plan, whatever is done after it.
        flight.work_on(on, &[Act::LargeFms(1)]);
        assert_eq!(flight.stored.used(), 2);
    }
}

/// Nothing goes in silence: the display says that every place is taken, and what was there stays.
///
/// [2: FPL-213 limit] [2: FPL-233]
#[test]
fn a_plan_that_has_no_place_is_refused_in_words() {
    for on in BOTH {
        let mut flight = Flight::new(&[&corner]);
        let other = through(&["A", "B"]);
        for _ in 0..PLANS {
            flight.stored.keep(&other).unwrap();
        }
        let changes = flight.stored.changes();
        flight.work_on(on, &[Act::FlightPlan]);
        assert!(flight.choose(on, "Store Flight Plan"));
        flight.work_on(on, &[Act::Enter]);
        let full = Some(PlanWindow::Fault(PlanFault::NoFreePlace));
        assert_eq!(flight.window(on), full);
        assert_eq!(flight.stored.changes(), changes);
        flight.work_on(on, &[Act::Enter]);
        assert_eq!(flight.window(on), None);
        // The key that takes back closes it too, and on the page a push of the knob.
        for (act, closes) in [(Act::Clear, true), (Act::PushFms, on == OTHER_SIDE)] {
            assert!(flight.choose(on, "Store Flight Plan"));
            flight.work_on(on, &[Act::Enter]);
            assert_eq!(flight.window(on), full);
            flight.work_on(on, &[act, Act::ClearReleased]);
            assert_eq!(flight.window(on).is_none(), closes);
        }
        assert_eq!(flight.stored.changes(), changes);
    }
}

/// [2: FPL-213 failure]
#[test]
fn an_empty_plan_or_a_deck_without_a_memory_offers_no_storing() {
    for on in BOTH {
        let mut flight = Flight::new(&[]);
        flight.work_on(on, &[Act::FlightPlan]);
        assert!(!flight.choose(on, "Store Flight Plan"));
    }
    let mut deck = Box::<Deck>::default();
    deck.counted.plan.change(&corner).unwrap();
    let hands = [Act::FlightPlan, Act::Menu].map(|act| Hand {
        on: OTHER_SIDE,
        act,
    });
    let events = Events::new();
    deck.step(
        Time::START.after(STEP),
        HandedOver::new(events.last(), &Readings::NONE),
        &hands,
        &EmptyNavDb,
    )
    .unwrap();
    let menu = deck
        .multi_function_display()
        .unwrap()
        .unit
        .shown()
        .menu
        .unwrap();
    let store = menu.options().find(|one| one.label == "Store Flight Plan");
    assert!(!store.unwrap().is_available);
}

/// The softkey, the key that takes back and the menu ask the same.
///
/// [2: FPL-217]
#[test]
fn a_plan_is_deleted_once_that_is_confirmed() {
    let ways: [&dyn Fn(&mut Flight); 3] = [
        &|flight| flight.set_up(&[DELETE]),
        &|flight| flight.set_up(&[Act::Clear, Act::ClearReleased]),
        &|flight| assert!(flight.choose(OTHER_SIDE, "Delete Flight Plan")),
    ];
    for ask in ways {
        let mut flight = with_three();
        // Without the cursor no plan is chosen.
        flight.set_up(&[DELETE]);
        assert_eq!(flight.asks(), None);
        flight.set_up(&[Act::PushFms, Act::LargeFms(1)]);
        let question = |answer| Some((CatalogueQuestion::Delete(2), answer));
        ask(&mut flight);
        assert_eq!(flight.asks(), question(Answer::Ok));
        flight.set_up(&[Act::SmallFms(1)]);
        assert_eq!(flight.asks(), question(Answer::Cancel));
        flight.set_up(&[Act::Enter]);
        assert_eq!((flight.asks(), flight.stored.used()), (None, 3));
        ask(&mut flight);
        flight.set_up(&[Act::Clear, Act::ClearReleased]);
        assert_eq!((flight.asks(), flight.stored.used()), (None, 3));
        ask(&mut flight);
        flight.set_up(&[Act::Enter]);
        // The others keep their places, and the cursor its own.
        let page = flight.catalogue();
        assert_eq!((page.used, page.free, page.info), (2, 97, None));
        assert_eq!(page.cursor, Some(1));
        assert_eq!(page.lines[1], None);
        assert_eq!(flight.listed(), [["A", "B"], ["E", "F"]]);
        // The active plan has nothing to do with it.
        assert_eq!(flight.deck.navigation().plan().legs().len(), 4);
        // Where no plan is there is nothing to delete.
        ask_nothing(&mut flight);
    }
}

fn ask_nothing(flight: &mut Flight) {
    flight.set_up(&[DELETE, Act::Clear, Act::ClearReleased]);
    assert_eq!(flight.asks(), None);
    let key = flight.right().softkeys[8].unwrap();
    assert_eq!((key.label, key.look), ("Delete", Look::Subdued));
}

/// [2: FPL-218]
#[test]
fn all_plans_are_deleted_on_the_ground_only() {
    let mut flight = with_three();
    for airborne in [Some(false), None] {
        flight.says.on_ground = airborne;
        assert!(!flight.choose(OTHER_SIDE, "Delete All"));
    }
    flight.says.on_ground = Some(true);
    assert!(flight.choose(OTHER_SIDE, "Delete All"));
    assert_eq!(
        flight.asks(),
        Some((CatalogueQuestion::DeleteAll, Answer::Ok))
    );
    for refuse in [
        [Act::SmallFms(1), Act::Enter],
        [Act::Clear, Act::ClearReleased],
    ] {
        flight.set_up(&refuse);
        assert_eq!((flight.asks(), flight.stored.used()), (None, 3));
        assert!(flight.choose(OTHER_SIDE, "Delete All"));
    }
    // It takes off before that is confirmed.
    flight.says.on_ground = Some(false);
    flight.set_up(&[Act::Enter]);
    assert_eq!((flight.asks(), flight.stored.used()), (None, 3));
    flight.says.on_ground = Some(true);
    assert!(flight.choose(OTHER_SIDE, "Delete All"));
    flight.set_up(&[Act::Enter]);
    assert_eq!((flight.asks(), flight.stored.used()), (None, 0));
    assert_eq!(flight.catalogue().free, PLANS);
    assert!(!flight.choose(OTHER_SIDE, "Delete All"));
}

/// The flight can be taken back to a deck of before, and the plans cannot: the page then has them as they are.
#[test]
fn a_deck_that_is_taken_back_shows_the_plans_that_are_there() {
    let mut flight = with_three();
    flight.set_up(&[Act::PushFms, Act::LargeFms(2)]);
    let mut before = Box::<Deck>::default();
    before.copy_from(&flight.deck);
    flight.set_up(&[DELETE, Act::Enter]);
    assert_eq!(flight.stored.used(), 2);
    flight.deck = before;
    flight.step();
    let page = flight.catalogue();
    assert_eq!((page.cursor, page.used, page.info), (Some(2), 2, None));
    assert_eq!(flight.listed(), [["A", "B"], ["C", "D"]]);
    flight.set_up(&[DELETE]);
    assert_eq!(flight.asks(), None);
    // What was asked of a plan that is deleted meanwhile goes with it.
    flight.set_up(&[Act::LargeFms(-1), DELETE]);
    assert!(flight.asks().is_some());
    flight.stored.delete(1).unwrap();
    flight.set_up(&[Act::Enter]);
    assert_eq!((flight.asks(), flight.catalogue().fault), (None, None));
    assert_eq!(flight.stored.used(), 1);
}

/// What was asked goes with the page, and when another window opens over it. The way back to the list does not
/// bring it back.
#[test]
fn what_is_not_confirmed_goes() {
    let ways: [(Act, &[Act]); 4] = [
        (Act::Menu, &[Act::Clear, Act::ClearReleased]),
        (Act::DirectTo, &[Act::DirectTo]),
        (Act::FlightPlan, &[Act::FlightPlan, Act::SmallFms(2)]),
        (Act::PushFms, &[]),
    ];
    for (leave, back) in ways {
        let mut flight = with_three();
        flight.set_up(&[Act::PushFms, DELETE]);
        assert!(flight.asks().is_some(), "{leave:?}");
        flight.set_up(&[leave]);
        let page = flight.right().catalogue;
        assert_eq!(page.and_then(|page| page.question), None, "{leave:?}");
        flight.set_up(back);
        assert_eq!(flight.right().title, "Flight Plan Catalog", "{leave:?}");
        assert_eq!(
            (flight.asks(), flight.stored.used()),
            (None, 3),
            "{leave:?}"
        );
    }
}
