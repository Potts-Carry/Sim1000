// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What lies on the maps is not in the deck, but lent to it by its host.

use super::marks::{airport_and_plan, settle, step_on};
use super::route::named;
use super::*;
use crate::flight_plan::tests::fix;

fn copy_of(deck: &Deck) -> Box<Deck> {
    let mut copy = Box::<Deck>::default();
    copy.copy_from(deck);
    copy
}

/// A deck that goes on with other layers has the same on its maps when each kind had its turn.
#[test]
fn a_copy_fills_empty_layers_again() {
    let (mut flight, region) = airport_and_plan();
    settle(&mut flight, &region, &[]);
    let before = flight.layers.clone();
    assert!(before.marks.iter().count() > 0);
    flight.deck = copy_of(&flight.deck);
    *flight.layers = Layers::NONE;
    settle(&mut flight, &region, &[]);
    assert_eq!(named(&flight).0, ["AAAA", "ONE", "TWO", "BBBB"]);
    let names = |layers: &Layers| layers.marks.iter().copied().collect::<Vec<_>>();
    assert_eq!(names(&flight.layers), names(&before));
}

/// When a flight is taken back the maps show the plan of then, although they were drawn since with another one after
/// as many changes.
#[test]
fn a_flight_that_is_taken_back_has_its_own_plan_on_the_map() {
    let mut flight = Flight::new(&[&corner]);
    flight.step();
    let (then, now) = (copy_of(&flight.deck), flight.now);
    let add = |flight: &mut Flight, ident: &'static str| {
        let one_more =
            |plan: &mut Plan<LEGS>, numbers: &mut Numbers| plan.add(fix(ident, 0.3), numbers);
        flight.deck.counted.plan.change(&one_more).unwrap();
        flight.step();
        let names = named(flight).0;
        assert!(names.iter().any(|name| name == ident), "{names:?}");
        names
    };
    let one = add(&mut flight, "MORE");
    (0..40).for_each(|_| flight.step());
    (flight.deck, flight.now) = (copy_of(&then), now);
    flight.step();
    assert_eq!(named(&flight).0, ["AAAA", "ONE", "TWO", "BBBB"]);
    let other = add(&mut flight, "OTHER");
    assert_eq!(one.len(), other.len());
    assert!(!other.contains(&"MORE".to_owned()));
    // The change comes before the first step.
    (flight.deck, flight.now) = (then, now);
    assert_eq!(add(&mut flight, "THIRD").len(), one.len());
}

/// Without power nothing stays there that would be shown again at once when it comes back.
#[test]
fn nothing_is_left_on_the_maps_without_power() {
    let (mut flight, region) = airport_and_plan();
    step_on(&mut flight, &region, Display::Flight, &TO_INSET);
    settle(&mut flight, &region, &[]);
    let Layers {
        marks, on_flight, ..
    } = &*flight.layers;
    assert!(marks.iter().count() > 0 && on_flight.iter().count() > 0);
    step(&mut flight, None, [0.0, 0.0], &[]);
    assert_eq!(*flight.layers, Layers::NONE);
}

/// A host that lends nothing has a deck that goes on, and the range of its maps can be turned.
#[test]
fn a_deck_goes_on_without_layers() {
    let mut flight = with_both(&[&corner]);
    for on in Display::ALL {
        flight.now = flight.now.after(STEP);
        let (now, deck, last) = (flight.now, &mut flight.deck, flight.events.last());
        flight.says.hand(flight.at, now, |readings| {
            let handed = HandedOver::new(last, readings);
            let hands = [hand(on, Act::Range(1))];
            deck.step(now, handed, &hands, &EmptyNavDb).unwrap();
        });
        assert_eq!(range(&flight, on).figure(), 40.0);
    }
}
