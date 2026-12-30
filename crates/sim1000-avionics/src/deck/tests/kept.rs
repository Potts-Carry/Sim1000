// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the deck keeps when a display loses its power, and when a new deck begins.

use super::*;
use crate::setup::profiles::{Basis, ProfileName};
use crate::setup::{Setup, TemperatureUnit};
use crate::user_points::{Comment, Reference, UserPoint};

/// [2: EIS-071]
#[test]
fn the_fuel_that_was_entered_outlives_the_power_of_its_display() {
    let mut deck = Deck::default();
    let events = Events::new();
    let mut now = Time::START;
    let mut with = |deck: &mut Deck, supply: f64, slots: &[u8]| {
        now = now.after(STEP);
        let report = Report {
            supply: volts(supply),
            ..Report::default()
        };
        let displays = [Message::measured(now, UnitKind::Display, 2, report)];
        let readings = Readings {
            displays: &displays,
            ..Readings::NONE
        };
        let hands: std::vec::Vec<_> = slots
            .iter()
            .map(|slot| Hand {
                on: Display::MultiFunction,
                act: Act::Softkey(*slot),
            })
            .collect();
        deck.step(
            now,
            HandedOver::new(events.last(), &readings),
            &hands,
            &EmptyNavDb,
        )
        .unwrap();
        deck.multi_function_display().is_some()
    };
    // Engine, System, GAL REM, 53 GAL.
    assert!(with(&mut deck, 28.0, &[1, 3, 8, 6]));
    assert!(!with(&mut deck, 0.0, &[]));
    // The page about the databases comes first, until the crew goes on.
    assert!(!with(&mut deck, 28.0, &[]));
    assert!(!with(&mut deck, 28.0, &[12]));
    assert!(with(&mut deck, 28.0, &[]));
    assert_eq!(deck.counted.fuel.remaining(), 53.0);
}

/// What the crew has set belongs to neither display, and it outlasts both, with its profiles. A host hands it to the
/// next deck, with which a flight begins.
///
/// [2: SYS-446] [2: SYS-470 normal]
#[test]
fn what_was_set_up_outlives_the_power_of_the_displays_and_the_deck() {
    let mut deck = Deck::default();
    let mut set = Setup::default();
    set.units.temperature = TemperatureUnit::Fahrenheit;
    deck.take_setup(set);
    let profiles = &mut deck.counted.profiles;
    let name = ProfileName::new("OURS").unwrap();
    profiles.create(name, Basis::Factory, &set).unwrap();
    let profiles = profiles.clone();
    let mut now = Time::START;
    for supply in [[0.0, 24.0], [24.0, 0.0], [0.0, 0.0], [24.0, 24.0]] {
        now = now.after(STEP);
        let one = |number, value| {
            let report = Report {
                supply: volts(value),
                ..Report::default()
            };
            Message::measured(now, UnitKind::Display, number, report)
        };
        let displays = [one(1, supply[0]), one(2, supply[1])];
        let readings = Readings {
            displays: &displays,
            ..Readings::NONE
        };
        let handed = HandedOver::new(Events::new().last(), &readings);
        deck.step(now, handed, &[], &EmptyNavDb).unwrap();
        let left = deck.flight_display().map(|on| on.unit.shown().units);
        let right = deck.multi_function_display();
        let right = right.map(|on| on.unit.shown().units);
        assert!(left.is_none_or(|units| units == set.units), "{supply:?}");
        assert!(right.is_none_or(|units| units == set.units), "{supply:?}");
        assert_eq!(*deck.crew_profiles(), profiles, "{supply:?}");
    }
    let mut next = Deck::default();
    next.take_setup(*deck.setup());
    next.take_crew_profiles(deck.crew_profiles());
    assert_eq!(*next.setup(), set);
    assert_eq!(*next.crew_profiles(), profiles);
}

/// [2: WPT-063]
#[test]
fn a_new_deck_gets_the_waypoints_that_are_not_temporary() {
    let mut points = UserPoints::default();
    for (name, is_temporary) in [("A", false), ("B", true)] {
        assert!(points.add(UserPoint {
            ident: Ident::new(name).unwrap(),
            at: LatLon::new(1.0, 2.0),
            reference: Reference::Place,
            comment: Comment::new("HOME").unwrap(),
            is_temporary,
        }));
    }
    let first = points.all()[0];
    // Its name is taken.
    assert!(!points.add(first));
    let mut deck = Deck::default();
    deck.take_user_points(&points);
    assert_eq!(deck.user_points().all(), [first]);
}

/// [2: FPL-202]
#[test]
fn the_plan_is_lost_when_both_displays_are_dark() {
    let mut deck = Deck::default();
    let two_points = &crate::flight_plan::tests::two_points;
    deck.counted.plan.change(two_points).unwrap();
    let mut now = Time::START;
    let legs = |deck: &Deck| deck.navigation().plan().legs().len();
    let mut supply = |deck: &mut Deck, [flight, multi_function]: [f64; 2]| {
        now = now.after(STEP);
        let one = |number, value| {
            let report = Report {
                supply: volts(value),
                ..Report::default()
            };
            Message::measured(now, UnitKind::Display, number, report)
        };
        let displays = [one(1, flight), one(2, multi_function)];
        let readings = Readings {
            displays: &displays,
            ..Readings::NONE
        };
        let handed = HandedOver::new(Events::new().last(), &readings);
        deck.step(now, handed, &[], &EmptyNavDb).unwrap();
    };
    for one_is_dark in [[24.0, 24.0], [0.0, 24.0], [24.0, 0.0]] {
        supply(&mut deck, one_is_dark);
        assert_eq!(legs(&deck), 4, "{one_is_dark:?}");
    }
    supply(&mut deck, [0.0, 0.0]);
    assert_eq!(legs(&deck), 0);
}
