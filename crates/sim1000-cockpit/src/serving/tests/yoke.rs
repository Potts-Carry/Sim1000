// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A yoke connection is refused repeatedly without disturbing active displays or held keys.

use super::*;

#[test]
fn a_yoke_that_is_refused_does_not_disturb_the_displays() {
    let mut deck = Loop::new();
    let left = cockpit(deck.serving.address());
    let right = screen(deck.serving.address(), Place::RIGHT);
    deck.picture(&left);
    deck.picture(&right);
    let transfer = |movement| {
        FromCockpit::Hand(Hand {
            place: Place::LEFT,
            control: Control::Key(Key::ComTransfer),
            movement,
        })
    };
    left.tell(transfer(Movement::Press));
    let yoke = screen(deck.serving.address(), Place::YOKE);
    deck.until("the refusal", |deck| {
        deck.serving.refused == Some((Place::YOKE, Reason::NoSuchPlace))
    });
    // It calls again in this time. The deck is paused, or the key would be held for too long.
    let mut tries = (0..10).filter_map(|_| {
        deck.until("the light", |_| !matches!(left.look(), Glass::Dark));
        deck.serving.beside().pause();
        stays_lit(&mut deck, &left)
    });
    assert_eq!(tries.next(), Some(true));
    drop(tries);
    assert!(!matches!(right.look(), Glass::Dark));
    // The server lets the link of the yoke begin and closes it at once, so the yoke itself may take it for
    // there for a moment.
    drop(yoke);
    for (place, is_there) in [
        (Place::LEFT, true),
        (Place::RIGHT, true),
        (Place::YOKE, false),
    ] {
        assert_eq!(deck.serving.server.cockpit(place).is_some(), is_there);
    }
    left.tell(transfer(Movement::Release));
    deck.until("the exchange", |deck| {
        !deck.serving.beside.asks().is_empty()
    });
}
