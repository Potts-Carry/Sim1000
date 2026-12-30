// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the displays show of the panel: the radio on which the crew talks, and a key that is stuck.

use super::*;
use crate::deck::Screen;
use crate::messages::Came;
use crate::radios::ComSign;
use crate::system_messages::About;

impl Cockpit {
    /// Which radios to talk with are green. Both displays show the same.
    fn green(&self) -> [bool; 2] {
        let [left, right] = Display::ALL.map(|which| match self.deck.screen(which).unwrap() {
            Screen::Flight(running) => running.unit.shown().com_radios.selected,
            Screen::Start(_) => panic!("the page of the start is open"),
            Screen::Pages(running) => running.unit.shown().com_radios.selected,
        });
        assert_eq!(left, right);
        left
    }

    /// What stands in the place of the arrow of each radio to talk with. Both displays show the same.
    fn signs(&self) -> [Option<ComSign>; 2] {
        let [left, right] = Display::ALL.map(|which| {
            let radios = match self.deck.screen(which).unwrap() {
                Screen::Flight(running) => running.unit.shown().com_radios,
                Screen::Start(_) => panic!("the page of the start is open"),
                Screen::Pages(running) => running.unit.shown().com_radios,
            };
            [radios.first, radios.second].map(|radio| radio.sign)
        });
        assert_eq!(left, right);
        left
    }

    /// Which radios have the message of a key that is stuck. The window for the messages is open.
    fn stuck(&self) -> [bool; 2] {
        let shown = self.deck.flight_display().unwrap().unit.shown();
        let window = shown.alerts().unwrap();
        [FIRST, SECOND].map(|which| {
            let about = About::KeyStuck(which);
            let mut all = window.all();
            all.any(|came| matches!(came, Came::System(message) if message.about == about))
        })
    }
}

/// [2: CNS-009] [2: CNS-050] [2: CNS-154] [2: CNS-219] [2: CNS-220]
#[test]
fn the_radios_on_which_the_crew_talks_are_green() {
    let mut cockpit = Cockpit::new();
    assert_eq!(cockpit.green(), [true, false]);
    cockpit.press(Key::Talk(SECOND));
    assert_eq!(cockpit.green(), [false, true]);
    // It is so in the step of the press already.
    cockpit.go(&[Hand::Press(Key::Talk(FIRST))]);
    assert_eq!(cockpit.green(), [true, false]);
    cockpit.go(&[Hand::Press(Key::Talk(SECOND))]);
    assert_eq!(cockpit.green(), [true, true], "each pilot has one");
    cockpit.go(&[
        Hand::Release(Key::Talk(FIRST)),
        Hand::Release(Key::Talk(SECOND)),
    ]);
    // While the crew talks to the passengers it talks on none.
    cockpit.hold(Key::Speaker, HELD);
    assert_eq!(cockpit.green(), [false, false]);
    cockpit.go(&[Hand::Talk(Seat::Pilot)]);
    assert_eq!(
        [FIRST, SECOND].map(|which| cockpit.panel().transmits(which)),
        [false; 2]
    );
    cockpit.go(&[Hand::Hush(Seat::Pilot)]);
    cockpit.hold(Key::Speaker, HELD);
    assert_eq!(cockpit.green(), [true, true]);
    // The panel fails, and the pilot is on the first radio.
    cockpit.press(Key::Talk(SECOND));
    cockpit.fault = Some(FaultKind::Hardware);
    cockpit.go(&[]);
    assert_eq!(cockpit.green(), [true, false]);
    cockpit.fault = None;
    cockpit.go(&[]);
    assert_eq!(cockpit.green(), [false, true]);
}

/// [2: CNS-190]
#[test]
fn a_key_that_is_held_for_35_seconds_ends_the_transmission_and_has_a_message() {
    for (radio, seat, stuck) in [
        (FIRST, Seat::Pilot, [true, false]),
        (SECOND, Seat::Copilot, [false, true]),
    ] {
        let mut cockpit = Cockpit::new();
        cockpit.step(&[Act::Softkey(12)]);
        cockpit.press(Key::Talk(radio));
        cockpit.go(&[Hand::Talk(seat)]);
        cockpit.wait(Duration::from_secs(35) - STEP);
        assert!(cockpit.panel().transmits(radio));
        assert_eq!(cockpit.stuck(), [false; 2]);
        cockpit.go(&[]);
        assert!(!cockpit.panel().transmits(radio));
        assert_eq!(cockpit.stuck(), stuck);
        cockpit.wait(Duration::from_secs(20));
        assert_eq!(cockpit.stuck(), stuck);
    }
    // In time let go, or let go when a cockpit has ended, it is not stuck.
    let mut cockpit = Cockpit::new();
    cockpit.step(&[Act::Softkey(12)]);
    for hand in [Hand::Hush(Seat::Pilot), Hand::Gone] {
        cockpit.go(&[Hand::Talk(Seat::Pilot)]);
        cockpit.wait(Duration::from_secs(34));
        cockpit.go(&[hand]);
        cockpit.wait(Duration::from_secs(10));
        assert_eq!(cockpit.stuck(), [false; 2], "{hand:?}");
    }
}

const SENDS: Option<ComSign> = Some(ComSign::Transmitting);

/// Beside some simulators the deck is told of the key for talking, and no radio says that it transmits.
///
/// [2: CNS-055] [2: CNS-221]
#[test]
fn a_radio_transmits_on_the_displays_while_somebody_talks_on_it() {
    for (radio, seat, signs) in [
        (FIRST, Seat::Pilot, [SENDS, None]),
        (SECOND, Seat::Copilot, [None, SENDS]),
    ] {
        let mut cockpit = Cockpit::new();
        cockpit.press(Key::Talk(radio));
        assert_eq!(cockpit.signs(), [None; 2]);
        // It is there in the step of the press already, and goes with the key.
        cockpit.go(&[Hand::Talk(seat)]);
        assert_eq!(cockpit.signs(), signs);
        cockpit.go(&[Hand::Hush(seat)]);
        assert_eq!(cockpit.signs(), [None; 2]);
        // The key is stuck: the radio has stopped, and the sign says so.
        cockpit.go(&[Hand::Talk(seat)]);
        cockpit.wait(Duration::from_secs(35) - STEP);
        assert_eq!(cockpit.signs(), signs);
        cockpit.go(&[]);
        assert_eq!(cockpit.signs(), [None; 2]);
    }
    // Each pilot has a radio.
    let mut cockpit = Cockpit::new();
    cockpit.go(&[FIRST, SECOND].map(|which| Hand::Press(Key::Talk(which))));
    cockpit.go(&[Hand::Talk(Seat::Copilot)]);
    assert_eq!(cockpit.signs(), [None, SENDS]);
    cockpit.go(&[Hand::Talk(Seat::Pilot)]);
    assert_eq!(cockpit.signs(), [SENDS, SENDS]);
    // Of a radio that the displays do not reach they show nothing.
    cockpit.coms = [None, cockpit.coms[1]];
    cockpit.go(&[]);
    assert_eq!(cockpit.signs(), [None, SENDS]);
    // A radio that tells it knows best itself, and hears nothing while it transmits.
    for (says, sign) in [(false, Some(ComSign::Receiving)), (true, SENDS)] {
        cockpit.com(SECOND).receiving = Reading::told(true);
        cockpit.com(SECOND).transmitting = Reading::told(says);
        cockpit.go(&[]);
        assert_eq!(cockpit.signs(), [None, sign]);
    }
    // Who talks to the passengers is on no radio.
    let mut cockpit = Cockpit::new();
    cockpit.hold(Key::Speaker, HELD);
    cockpit.go(&[Hand::Talk(Seat::Pilot)]);
    assert_eq!(cockpit.signs(), [None; 2]);
}

/// [2: CNS-222]
#[test]
fn a_key_is_stuck_35_seconds_after_its_press_whatever_the_radio_does() {
    // It has been held since before the crew chose the other radio.
    let mut cockpit = Cockpit::new();
    cockpit.step(&[Act::Softkey(12)]);
    cockpit.go(&[Hand::Talk(Seat::Pilot)]);
    cockpit.wait(Duration::from_secs(30));
    cockpit.press(Key::Talk(SECOND));
    cockpit.wait(Duration::from_secs(5) - STEP * 3);
    assert!(cockpit.panel().transmits(SECOND));
    assert_eq!(cockpit.stuck(), [false; 2]);
    cockpit.go(&[]);
    assert!(!cockpit.panel().transmits(SECOND));
    assert_eq!(cockpit.stuck(), [false, true]);
    // It is the same key, wherever it talks.
    cockpit.press(Key::Talk(FIRST));
    let stuck = [FIRST, SECOND].map(|which| cockpit.panel().is_stuck(which));
    assert_eq!(stuck, [true, false]);
    // Neither pilot holds the key for too long, though the radio transmits for longer without a break.
    for tells in [false, true] {
        let mut cockpit = Cockpit::new();
        cockpit.step(&[Act::Softkey(12)]);
        if tells {
            cockpit.com(FIRST).transmitting = Reading::told(true);
        }
        cockpit.go(&[Hand::Talk(Seat::Pilot)]);
        for (next, last) in [
            (Seat::Copilot, Seat::Pilot),
            (Seat::Pilot, Seat::Copilot),
            (Seat::Copilot, Seat::Pilot),
        ] {
            cockpit.wait(Duration::from_secs(20));
            cockpit.go(&[Hand::Talk(next), Hand::Hush(last)]);
            assert!(cockpit.panel().transmits(FIRST));
            assert_eq!(cockpit.stuck(), [false; 2], "{next:?}");
        }
        cockpit.go(&[Hand::Hush(Seat::Copilot)]);
        // If the radio goes on by itself, that counts from here.
        cockpit.wait(Duration::from_secs(35) - STEP);
        assert_eq!(cockpit.stuck(), [false; 2]);
        cockpit.go(&[]);
        assert_eq!(cockpit.stuck(), [tells, false]);
    }
}

/// It goes on transmitting without its display, and the crew has to know.
///
/// [2: CNS-222 limit]
#[test]
fn a_radio_whose_display_is_dark_can_be_stuck_too() {
    for mut cockpit in Cockpit::each() {
        cockpit.com(SECOND).transmitting = Reading::told(true);
        cockpit.wait(Duration::from_secs(35));
        assert!(!cockpit.panel().is_stuck(SECOND));
        cockpit.go(&[]);
        assert!(cockpit.panel().is_stuck(SECOND));
        assert!(!cockpit.panel().is_stuck(FIRST));
    }
}

/// After an event nobody knows for how long the radio has transmitted, so that counts from there.
#[test]
fn an_event_ends_the_count_of_a_radio_that_transmits() {
    for what in [Happening::Rewind, Happening::ClockSet] {
        let mut cockpit = Cockpit::new();
        cockpit.com(FIRST).transmitting = Reading::told(true);
        cockpit.wait(Duration::from_secs(20));
        let event = cockpit.events.happen(cockpit.now, Of::Deck, what);
        cockpit.deck.hear(&event).unwrap();
        cockpit.wait(Duration::from_secs(35));
        assert!(!cockpit.panel().is_stuck(FIRST), "{what:?}");
        cockpit.go(&[]);
        assert!(cockpit.panel().is_stuck(FIRST), "{what:?}");
    }
}
