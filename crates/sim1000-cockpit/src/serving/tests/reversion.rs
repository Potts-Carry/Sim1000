// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What puts the displays in the cockpit of the simulator into reversion.

use sim1000_avionics::deck::Screen;

use super::*;

impl Loop {
    /// Which displays have the engine strip beside the flight instruments, from the left.
    fn mode(&mut self) -> [bool; 2] {
        Display::ALL.map(|which| match self.serving.beside().screen(which) {
            Some(Screen::Flight(running)) => running.unit.shown().engine.is_some(),
            _ => false,
        })
    }
}

/// The word of the red key comes over the link of either display, though it is on neither.
///
/// [2: CNS-047]
#[test]
fn the_red_key_reaches_the_deck_over_the_link_of_a_display() {
    for over in 0..2 {
        let mut deck = Loop::new();
        let both = [Place::LEFT, Place::RIGHT].map(|place| screen(deck.serving.address(), place));
        for screen in &both {
            deck.picture(screen);
        }
        assert_eq!(deck.mode(), [false, false]);
        both[over].tell(FromCockpit::Hand(Hand {
            place: Place::AUDIO,
            control: Control::Key(Key::Backup),
            movement: Movement::Press,
        }));
        for screen in &both {
            deck.picture(screen);
        }
        assert_eq!(deck.mode(), [true, true], "{over}");
    }
}

/// The simulator takes the supply of a display away.
///
/// [2: SYS-075 failure]
#[test]
fn a_display_without_a_supply_puts_the_other_one_into_reversion() {
    for (fails, mode) in [(Place::LEFT, [false, true]), (Place::RIGHT, [true, false])] {
        let mut deck = Loop::new();
        let [left, right] =
            [Place::LEFT, Place::RIGHT].map(|place| screen(deck.serving.address(), place));
        for screen in [&left, &right] {
            deck.picture(screen);
        }
        let (dark, lit) = if fails == Place::LEFT {
            (left, right)
        } else {
            (right, left)
        };
        dark.tell(FromCockpit::Power(Power::Share(0.0)));
        deck.until("the dark", |_| matches!(dark.look(), Glass::Dark));
        deck.picture(&lit);
        assert_eq!(deck.mode(), mode);
    }
}
