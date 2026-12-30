// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Disconnecting one cockpit screen releases only that screen's held keys.

use sim1000_avionics::audio_panel::lamps::Lamp;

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

impl Loop {
    /// One with both displays in the cockpit, each over its own link.
    fn with_both() -> (Self, [cockpit_screen::Screen; 2]) {
        let mut deck = Self::new();
        let both = [Place::LEFT, Place::RIGHT].map(|place| screen(deck.serving.address(), place));
        for screen in &both {
            deck.picture(screen);
        }
        (deck, both)
    }

    /// Attends to what is heard until it is `done`, while the clock of the deck stands still. A busy computer would
    /// else hold the keys for longer.
    fn hear(&mut self, what: &str, mut done: impl FnMut(&Serving<Talks, Film>) -> bool) {
        let end = Instant::now() + Duration::from_secs(20);
        self.serving.attend();
        while !done(&self.serving) {
            // It also rings for what nobody waits for here.
            let rest = end.saturating_duration_since(Instant::now());
            let rung = self.bell.recv_timeout(rest);
            assert_eq!(rung, Ok(()), "{what} does not come");
            self.serving.attend();
        }
    }

    /// Does this to a key of the audio panel in the cockpit at `place`.
    fn work(&mut self, screen: &cockpit_screen::Screen, place: Place, key: Key, does: Movement) {
        let held = |serving: &Serving<Talks, Film>| {
            let keys = serving.audio_keys.iter();
            keys.filter(|(its, _)| *its == place).count()
        };
        let before = held(&self.serving);
        // Both cockpits work the same panel.
        screen.tell(FromCockpit::Hand(Hand {
            place: Place::AUDIO,
            control: Control::Key(key),
            movement: does,
        }));
        self.hear("the hand", |serving| held(serving) != before);
        self.turn();
    }

    fn hear_the_end(&mut self, screen: cockpit_screen::Screen, place: Place) {
        drop(screen);
        self.hear("the end", |serving| serving.server.cockpit(place).is_none());
        // It is noted before the place is free.
        self.serving.attend();
    }

    /// Whether the crew talks to the passengers after the time for which a key is held for that, and whether the speaker
    /// is on.
    fn address(&mut self) -> [bool; 2] {
        for _ in 0..110 {
            self.turn();
        }
        let panel = self.serving.beside.audio_panel();
        [Lamp::Address, Lamp::Speaker].map(|lamp| panel.light(lamp).is_some())
    }

    fn talks_on(&mut self) -> [bool; 2] {
        self.serving.beside.audio_panel().talks_on()
    }
}

#[test]
fn the_keys_of_the_audio_panel_are_let_go_with_the_cockpit_that_held_them() {
    let (mut deck, [left, right]) = Loop::with_both();
    deck.work(&left, Place::LEFT, Key::MicCom1, Movement::Press);
    deck.work(&left, Place::LEFT, Key::Speaker, Movement::Press);
    deck.hear_the_end(left, Place::LEFT);
    assert_eq!(deck.address(), [false, true]);
    // Together with the other one it would give each pilot a radio.
    deck.work(&right, Place::RIGHT, Key::MicCom2, Movement::Press);
    assert_eq!(deck.talks_on(), [false, true]);
}

#[test]
fn a_key_of_the_audio_panel_that_only_the_other_cockpit_holds_stays_held() {
    let (mut deck, [left, right]) = Loop::with_both();
    deck.work(&right, Place::RIGHT, Key::MicCom1, Movement::Press);
    deck.work(&left, Place::LEFT, Key::Speaker, Movement::Press);
    deck.hear_the_end(left, Place::LEFT);
    deck.work(&right, Place::RIGHT, Key::MicCom2, Movement::Press);
    assert_eq!(deck.talks_on(), [true, true]);
}

/// A key is held until the last of the two has gone from it.
#[test]
fn a_key_of_the_audio_panel_that_both_cockpits_hold_stays_held_in_one() {
    for (both_go, addresses) in [(false, true), (true, false)] {
        let (mut deck, [left, right]) = Loop::with_both();
        deck.work(&left, Place::LEFT, Key::Speaker, Movement::Press);
        deck.work(&right, Place::RIGHT, Key::Speaker, Movement::Press);
        deck.hear_the_end(left, Place::LEFT);
        let stays = if both_go {
            deck.hear_the_end(right, Place::RIGHT);
            None
        } else {
            Some(right)
        };
        assert_eq!(deck.address(), [addresses, true]);
        drop(stays);
    }
}

/// The other cockpit had held it too, and had let it go.
#[test]
fn a_key_of_the_audio_panel_that_was_let_go_before_is_not_held_any_more() {
    let (mut deck, [left, right]) = Loop::with_both();
    deck.work(&left, Place::LEFT, Key::Speaker, Movement::Press);
    deck.work(&left, Place::LEFT, Key::Speaker, Movement::Release);
    deck.work(&right, Place::RIGHT, Key::Speaker, Movement::Press);
    deck.hear_the_end(right, Place::RIGHT);
    // The short press has switched the speaker off.
    assert_eq!(deck.address(), [false, false]);
    drop(left);
}
