// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Disconnecting one cockpit screen releases only that screen's held keys.

use super::*;

#[test]
fn leaving_left_cockpit_keeps_right_key_held() {
    let mut deck = Loop::new();
    let left = cockpit(deck.serving.address());
    let right = screen(deck.serving.address(), Place::RIGHT);
    deck.picture(&left);
    deck.picture(&right);

    let com_transfer = |movement| {
        FromCockpit::Hand(Hand {
            place: Place::RIGHT,
            control: Control::Key(Key::ComTransfer),
            movement,
        })
    };
    right.tell(com_transfer(Movement::Press));
    deck.until("right press", |deck| deck.serving.beside.has_acted());
    drop(left);
    deck.until("left leaves", |deck| {
        deck.serving.server.cockpit(Place::LEFT).is_none()
    });
    right.tell(com_transfer(Movement::Release));
    deck.until("right transfer", |deck| {
        deck.serving
            .beside
            .asks()
            .iter()
            .any(|tune| tune.standby.is_some())
    });
}
