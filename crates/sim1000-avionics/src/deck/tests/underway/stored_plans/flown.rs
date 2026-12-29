// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A stored plan that is flown, turned round or copied.

use avionics_plan::Direct;

use super::super::compensated::{TO_THE_TEMPERATURE, made, there};
use super::super::held::course;
use super::*;
use crate::flight_plan::Phase;
use crate::stored_plans::StoredFault;

const ACTIVATE: Act = Act::Softkey(5);
const INVERT: Act = Act::Softkey(6);
const COPY: Act = Act::Softkey(8);

/// What the crew does, and what the page asks then.
type Way<'a> = (&'a dyn Fn(&mut Flight), CatalogueQuestion);

impl Flight {
    /// The points of the active plan in their order.
    pub(super) fn active_plan(&self) -> Vec<String> {
        let legs = self.deck.navigation().plan().legs().iter();
        let points = legs.filter_map(|leg| leg.point());
        points
            .map(|point| point.ident.as_str().to_owned())
            .collect()
    }
}

/// A flight along the corner, with that plan and one over three points in the memory. The cursor is on that.
pub(super) fn over_three() -> Flight {
    let mut flight = Flight::new(&[&corner]);
    flight.activate(1);
    flight.stored.keep(&plan(&[&corner])).unwrap();
    flight.stored.keep(&through(&["A", "B", "C"])).unwrap();
    flight.open_catalogue();
    flight.set_up(&[Act::PushFms, Act::LargeFms(1)]);
    flight
}

/// Asks for it in this way, refuses it with both answers, and asks again.
fn refuse_twice(flight: &mut Flight, ask: &dyn Fn(&mut Flight), question: CatalogueQuestion) {
    let (before, changes) = (flight.active_plan(), flight.stored.changes());
    for refuse in [
        [Act::SmallFms(1), Act::Enter],
        [Act::Clear, Act::ClearReleased],
    ] {
        ask(flight);
        assert_eq!(flight.asks(), Some((question, Answer::Ok)));
        flight.set_up(&refuse);
        assert_eq!(flight.asks(), None);
        assert_eq!(flight.active_plan(), before);
        assert_eq!(flight.stored.changes(), changes);
    }
    ask(flight);
}

/// [2: FPL-075] [2: FPL-202] [2: FPL-215]
#[test]
fn a_stored_plan_is_flown_in_the_place_of_the_active_one() {
    let ways: [Way<'_>; 3] = [
        (
            &|flight| flight.set_up(&[ACTIVATE]),
            CatalogueQuestion::Activate,
        ),
        (
            &|flight| flight.set_up(&[Act::Enter]),
            CatalogueQuestion::ActivateOrEdit,
        ),
        (
            &|flight| assert!(flight.choose(OTHER_SIDE, "Activate Flight Plan")),
            CatalogueQuestion::Activate,
        ),
    ];
    for (ask, question) in ways {
        let mut flight = over_three();
        // The crew is at work in the window of the other display.
        flight.work(&[Act::FlightPlan, Act::SmallFms(2)]);
        assert!(flight.left().window.is_some());
        refuse_twice(&mut flight, ask, question);
        let there = flight.stored.on_the_shelf(1);
        let changes = flight.deck.counted.plan.changes();
        flight.set_up(&[Act::Enter]);
        assert_eq!((flight.asks(), flight.catalogue().fault), (None, None));
        assert_eq!(flight.active_plan(), ["A", "B", "C"]);
        assert_eq!(flight.goal(), "B");
        assert_eq!(flight.deck.counted.plan.changes(), changes.wrapping_add(1));
        // What was entered there is gone with the line on which that was.
        assert_eq!(flight.left().window, Some(PlanWindow::Modified));
        // The stored one stays as it is, also when the active one is changed.
        flight.deck.counted.plan.command(&PlanCommand::Clear);
        flight.step();
        assert_eq!(flight.stored.on_the_shelf(1), there);
        assert_eq!(flight.stored.used(), 2);
    }
}

/// [2: FPL-201] [2: FPL-208]
#[test]
fn a_stored_plan_is_flown_the_other_way() {
    let ways: [&dyn Fn(&mut Flight); 2] = [&|flight| flight.set_up(&[INVERT]), &|flight| {
        assert!(flight.choose(OTHER_SIDE, "Invert & Activate FPL?"))
    }];
    for ask in ways {
        let mut flight = over_three();
        flight.set_up(&[Act::LargeFms(-1)]);
        // At BBBB, where the way back begins.
        flight.at = Some(LatLon::new(0.1, 0.2));
        refuse_twice(&mut flight, ask, CatalogueQuestion::Invert);
        let there = flight.stored.on_the_shelf(0);
        flight.set_up(&[Act::Enter]);
        assert_eq!(flight.active_plan(), ["BBBB", "TWO", "ONE", "AAAA"]);
        assert_eq!(flight.goal(), "TWO");
        assert_eq!(flight.stored.on_the_shelf(0), there);
        // As it is it is flown the way in which it was stored.
        flight.at = Some(LatLon::new(0.0, 0.0));
        flight.set_up(&[ACTIVATE, Act::Enter]);
        assert_eq!(flight.active_plan(), ["AAAA", "ONE", "TWO", "BBBB"]);
        assert_eq!(flight.goal(), "ONE");
        assert_eq!(flight.stored.on_the_shelf(0), there);
    }
}

/// [2: FPL-234]
#[test]
fn the_flight_goes_on_along_the_leg_that_is_not_over() {
    // Six miles behind ONE on the way to TWO.
    let mut flight = over_three();
    flight.set_up(&[Act::LargeFms(-1)]);
    flight.at = Some(LatLon::new(0.1, 0.05));
    flight.says.track_deg = Some(90.0);
    flight.set_up(&[ACTIVATE, Act::Enter]);
    assert_eq!(flight.goal(), "TWO");
    // At AAAA, where the way back ends, every leg before the last one is over.
    let mut flight = over_three();
    flight.set_up(&[Act::LargeFms(-1), INVERT, Act::Enter]);
    assert_eq!(flight.goal(), "AAAA");
    // Where nobody knows the place it begins with the first leg.
    let mut flight = over_three();
    flight.at = None;
    flight.set_up(&[ACTIVATE, Act::Enter]);
    assert_eq!(flight.goal(), "B");
    // One point has no leg to fly.
    let mut flight = over_three();
    flight.stored.keep(&through(&["D"])).unwrap();
    flight.set_up(&[Act::LargeFms(1), ACTIVATE, Act::Enter]);
    assert_eq!(flight.active_plan(), ["D"]);
    assert!(flight.deck.navigation().active().is_none());
}

/// By where the aircraft is reckoned to be, the first leg is over. Where that is not known either it is the first one.
///
/// [2: FPL-234 failure]
#[test]
fn without_satellites_the_reckoned_place_says_which_leg_is_over() {
    for (from, goal) in [(Some(LatLon::new(1.2, 0.0)), "C"), (None, "B")] {
        let mut flight = Flight::new(&[&two_points]);
        flight.at = from;
        flight.activate(2);
        flight.stored.keep(&through(&["A", "B", "C"])).unwrap();
        flight.open_catalogue();
        flight.at = None;
        flight.set_up(&[Act::PushFms, ACTIVATE]);
        assert_eq!(flight.deck.is_reckoning(), from.is_some());
        flight.set_up(&[Act::Enter]);
        assert_eq!(flight.goal(), goal);
    }
}

/// The phase that the flight has at a place without a track or a heading stays when that is lost with the next step.
#[test]
fn a_stored_plan_flown_without_a_direction_keeps_its_phase() {
    let mut flight = Flight::new(&[&two_points]);
    flight.says.track_deg = None;
    flight.at = Some(LatLon::new(0.0, 0.0));
    flight.stored.keep(&plan(&[&there])).unwrap();
    flight.open_catalogue();
    assert_eq!(course(&flight).phase, Some(Phase::Enroute));
    flight.set_up(&[Act::PushFms, ACTIVATE, Act::Enter]);
    assert_eq!(flight.goal(), "KBBB");
    flight.at = None;
    flight.step();
    assert_eq!(course(&flight).phase, Some(Phase::Terminal));
}

/// The plan that comes has the same airport at its end.
///
/// [2: FPL-234 limit]
#[test]
fn the_temperature_at_the_destination_goes_with_the_plan_before() {
    let mut flight = Flight::new(&[&there]);
    flight.stored.keep(&plan(&[&there])).unwrap();
    flight.work(&TO_THE_TEMPERATURE);
    flight.work(&[Act::SmallFms(-29)]);
    let air = |flight: &Flight| made(flight).0.unwrap();
    assert_eq!(air(&flight), ("KBBB".to_owned(), Some(-29)));
    flight.open_catalogue();
    flight.set_up(&[Act::PushFms, ACTIVATE, Act::Enter]);
    assert_eq!(flight.active_plan(), ["KAAA", "KBBB"]);
    assert_eq!(air(&flight), ("KBBB".to_owned(), None));
}

/// A direct course goes with the plan to which it led.
#[test]
fn a_direct_course_ends_with_another_plan() {
    let mut flight = over_three();
    let to = flight.deck.navigation().plan().legs()[2].id();
    let direct = PlanCommand::DirectTo {
        leg: to,
        direct: Direct::default(),
    };
    let here = Here { at: flight.at };
    flight.deck.counted.plan.carry_out(&direct, here).unwrap();
    flight.step();
    let is_direct = |flight: &Flight| {
        let active = flight.deck.navigation().active();
        active.unwrap().direct().is_some()
    };
    assert!(is_direct(&flight));
    flight.set_up(&[ACTIVATE, Act::Enter]);
    assert!(!is_direct(&flight));
    assert_eq!(flight.goal(), "B");
}

/// [2: FPL-216]
#[test]
fn a_plan_is_copied_to_the_first_free_place() {
    let ways: [&dyn Fn(&mut Flight); 2] = [&|flight| flight.set_up(&[COPY]), &|flight| {
        assert!(flight.choose(OTHER_SIDE, "Copy Flight Plan"))
    }];
    for ask in ways {
        let mut flight = over_three();
        flight.stored.keep(&through(&["D"])).unwrap();
        flight.stored.delete(0).unwrap();
        flight.step();
        refuse_twice(&mut flight, ask, CatalogueQuestion::Copy(1));
        flight.set_up(&[Act::Enter]);
        assert_eq!(flight.stored.used(), 3);
        assert_eq!(flight.stored.on_the_shelf(0), flight.stored.on_the_shelf(1));
        assert_eq!(flight.listed()[0], ["A", "C"]);
        assert_eq!(flight.catalogue().cursor, Some(1));
        assert_eq!(flight.active_plan(), ["AAAA", "ONE", "TWO", "BBBB"]);
        // The other display stores one before that is confirmed: the free place is another one now.
        ask(&mut flight);
        assert_eq!(
            flight.asks(),
            Some((CatalogueQuestion::Copy(4), Answer::Ok))
        );
        flight.work(&[Act::FlightPlan]);
        assert!(flight.choose(Display::Flight, "Store Flight Plan"));
        flight.work(&[Act::Enter]);
        assert_eq!(flight.asks(), None);
        ask(&mut flight);
        assert_eq!(
            flight.asks(),
            Some((CatalogueQuestion::Copy(5), Answer::Ok))
        );
    }
}

/// [2: FPL-216 limit]
#[test]
fn a_full_memory_takes_no_copy_and_says_so() {
    let mut flight = over_three();
    while flight.stored.copy(0).is_ok() {}
    assert_eq!(flight.stored.used(), PLANS);
    let changes = flight.stored.changes();
    flight.set_up(&[COPY]);
    let page = flight.catalogue();
    assert_eq!((page.question, page.fault), (None, Some(StoredFault::Full)));
    // The ring does not take that away, and a push does.
    flight.set_up(&[Act::LargeFms(1)]);
    assert_eq!(flight.catalogue().fault, Some(StoredFault::Full));
    assert_eq!(flight.catalogue().cursor, Some(1));
    flight.set_up(&[Act::Enter]);
    assert_eq!(flight.catalogue().fault, None);
    assert_eq!(flight.stored.changes(), changes);
}
