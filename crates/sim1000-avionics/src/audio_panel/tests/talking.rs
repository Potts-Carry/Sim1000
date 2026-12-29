// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! On which radio the crew talks, and which it hears.

use super::*;

const TALKS: [Lamp; 2] = [Lamp::Talk(FIRST), Lamp::Talk(SECOND)];
const HEARS: [Lamp; 2] = [Lamp::HearCom(FIRST), Lamp::HearCom(SECOND)];

impl Cockpit {
    fn lights(&self, lamps: [Lamp; 2]) -> [Option<Light>; 2] {
        lamps.map(|lamp| self.light(lamp))
    }

    /// Which lamps for the microphones and which for the receivers are lit.
    fn radios(&self) -> [[bool; 2]; 2] {
        [TALKS, HEARS].map(|lamps| self.lights(lamps).map(|light| light.is_some()))
    }

    /// The simulator says on which radio its own panel lets the crew talk.
    fn say(&mut self, selected: [Option<bool>; 2]) {
        for (which, selected) in [FIRST, SECOND].into_iter().zip(selected) {
            let told = selected.map_or(Reading::no_data(), Reading::told);
            self.com(which).selected_to_transmit = told;
        }
        self.go(&[]);
    }

    /// Presses both keys for the microphones together, this one a little earlier.
    fn split(&mut self, earlier: Which) {
        let later = if earlier == FIRST { SECOND } else { FIRST };
        self.go(&[Hand::Press(Key::Talk(earlier))]);
        self.go(&[Hand::Press(Key::Talk(later))]);
        self.go(&[Hand::Release(Key::Talk(earlier))]);
        self.go(&[Hand::Release(Key::Talk(later))]);
    }
}

/// [2: CNS-018] [2: CNS-019] [2: CNS-206]
#[test]
fn a_microphone_key_selects_the_radio_and_brings_its_receiver_along() {
    for mut cockpit in Cockpit::each() {
        cockpit.press(Key::Talk(SECOND));
        assert_eq!(cockpit.radios(), [[false, true], [false, true]]);
        assert_eq!(cockpit.panel().talks_on(), [false, true]);
        cockpit.press(Key::Talk(FIRST));
        assert_eq!(cockpit.radios(), [[true, false], [true, false]]);
        assert_eq!(cockpit.panel().talks_on(), [true, false]);
        // The same key again changes nothing.
        cockpit.press(Key::Talk(FIRST));
        assert_eq!(cockpit.radios(), [[true, false], [true, false]]);
        // A receiver that the crew added stays.
        cockpit.press(Key::HearCom(SECOND));
        assert_eq!(cockpit.radios(), [[true, false], [true, true]]);
        cockpit.press(Key::Talk(SECOND));
        assert_eq!(cockpit.radios(), [[false, true], [false, true]]);
        cockpit.press(Key::HearCom(FIRST));
        cockpit.press(Key::Talk(FIRST));
        assert_eq!(cockpit.radios(), [[true, false], [true, true]]);
        cockpit.press(Key::Talk(SECOND));
        assert_eq!(cockpit.radios(), [[false, true], [true, true]]);
        // One that it took away stays away until its microphones are chosen anew.
        cockpit.press(Key::HearCom(SECOND));
        assert_eq!(cockpit.radios(), [[false, true], [true, false]]);
        cockpit.press(Key::Talk(SECOND));
        assert_eq!(cockpit.radios(), [[false, true], [true, true]]);
        // Taken off and put on by its own key, one that came along is the choice of the crew.
        cockpit.press(Key::HearCom(SECOND));
        cockpit.press(Key::HearCom(SECOND));
        cockpit.press(Key::Talk(FIRST));
        assert_eq!(cockpit.radios(), [[true, false], [true, true]]);
    }
}

/// [2: CNS-020] [2: CNS-191] [2: CNS-214]
#[test]
fn the_lamp_of_the_radio_flashes_for_as_long_as_somebody_holds_the_key_for_talking() {
    for mut cockpit in Cockpit::each() {
        for (radio, dark) in [(SECOND, 0), (FIRST, 1)] {
            cockpit.press(Key::Talk(radio));
            let lamp = Lamp::Talk(radio);
            for seat in [Seat::Pilot, Seat::Copilot] {
                assert_eq!(cockpit.light(lamp), WHITE);
                assert!(!cockpit.panel().transmits(radio));
                // A host may tell a key that is held more than once.
                cockpit.go(&[Hand::Talk(seat)]);
                cockpit.wait(Duration::from_secs(20));
                cockpit.go(&[Hand::Talk(seat), Hand::Talk(seat)]);
                assert!(cockpit.panel().transmits(radio), "{seat:?}");
                assert_eq!(cockpit.light(lamp), FLASHES);
                assert_eq!(cockpit.light(TALKS[dark]), None);
                // The radio stops after 35 seconds, and the lamp does not.
                cockpit.wait(Duration::from_secs(15) - STEP * 2);
                assert!(cockpit.panel().transmits(radio), "{seat:?}");
                cockpit.go(&[]);
                assert!(!cockpit.panel().transmits(radio), "{seat:?}");
                assert!(cockpit.panel().is_held_to_talk(radio));
                cockpit.wait(Duration::from_secs(60));
                assert_eq!(cockpit.light(lamp), FLASHES);
                cockpit.go(&[Hand::Hush(seat)]);
                assert_eq!(cockpit.light(lamp), WHITE);
            }
        }
    }
}

/// [2: CNS-215]
#[test]
fn the_lamp_flashes_too_when_only_the_radio_says_that_it_transmits() {
    for mut cockpit in Cockpit::each() {
        for (which, lamp, other) in [(FIRST, TALKS[0], TALKS[1]), (SECOND, TALKS[1], TALKS[0])] {
            cockpit.com(which).transmitting = Reading::told(true);
            cockpit.go(&[]);
            let is_selected = cockpit.light(lamp).is_some();
            assert_eq!(
                cockpit.light(lamp),
                is_selected.then_some(FLASHES).flatten()
            );
            assert_eq!(
                cockpit.light(other),
                (!is_selected).then_some(WHITE).flatten()
            );
            cockpit.com(which).transmitting = Reading::told(false);
            cockpit.go(&[]);
            cockpit.press(Key::Talk(SECOND));
        }
    }
}

/// [2: CNS-192] [2: CNS-205] [2: CNS-206]
#[test]
fn both_microphone_keys_together_give_each_pilot_a_radio() {
    for (mut cockpit, earlier) in Cockpit::each().into_iter().zip([FIRST, SECOND]) {
        cockpit.split(earlier);
        assert_eq!(cockpit.radios(), [[true, true], [true, true]]);
        assert_eq!(cockpit.panel().talks_on(), [true, true]);
        for (seat, lights, transmits) in [
            (Seat::Pilot, [FLASHES, WHITE], [true, false]),
            (Seat::Copilot, [WHITE, FLASHES], [false, true]),
        ] {
            cockpit.go(&[Hand::Talk(seat)]);
            assert_eq!(cockpit.lights(TALKS), lights, "{seat:?}");
            let panel = cockpit.panel();
            assert_eq!([FIRST, SECOND].map(|it| panel.transmits(it)), transmits);
            // Of the two the one whose key is stuck goes on flashing.
            cockpit.wait(Duration::from_secs(36));
            assert_eq!(cockpit.lights(TALKS), lights, "{seat:?}");
            cockpit.go(&[Hand::Hush(seat)]);
            assert_eq!(cockpit.lights(TALKS), [WHITE, WHITE]);
        }
        cockpit.go(&[Hand::Talk(Seat::Pilot), Hand::Talk(Seat::Copilot)]);
        assert_eq!(cockpit.lights(TALKS), [FLASHES, FLASHES]);
        cockpit.go(&[Hand::Gone]);
        assert_eq!(cockpit.lights(TALKS), [WHITE, WHITE]);
        // Either key alone ends it.
        cockpit.press(Key::Talk(earlier));
        let is_first = earlier == FIRST;
        assert_eq!(cockpit.radios(), [[is_first, !is_first]; 2]);
        // One step is together as well, and one after the other is not.
        cockpit.go(&[
            Hand::Press(Key::Talk(FIRST)),
            Hand::Press(Key::Talk(SECOND)),
        ]);
        assert_eq!(cockpit.panel().talks_on(), [true, true]);
        cockpit.go(&[
            Hand::Release(Key::Talk(FIRST)),
            Hand::Release(Key::Talk(SECOND)),
        ]);
        cockpit.press(Key::Talk(FIRST));
        cockpit.press(Key::Talk(SECOND));
        assert_eq!(cockpit.panel().talks_on(), [false, true]);
    }
}

/// [2: CNS-206]
#[test]
fn what_the_simulator_says_anew_of_its_own_panel_counts_like_a_key() {
    let (yes, no) = (Some(true), Some(false));
    for mut cockpit in Cockpit::each() {
        cockpit.say([no, yes]);
        assert_eq!(cockpit.radios(), [[false, true], [false, true]]);
        // It only repeats that, and does not take back what the crew does here.
        cockpit.press(Key::Talk(FIRST));
        cockpit.wait(Duration::from_secs(5));
        assert_eq!(cockpit.radios(), [[true, false], [true, false]]);
        // A radio that is not heard for a while says nothing new when it comes back.
        cockpit.say([None, None]);
        cockpit.say([no, yes]);
        assert_eq!(cockpit.radios(), [[true, false], [true, false]]);
        cockpit.say([yes, no]);
        cockpit.say([no, yes]);
        assert_eq!(cockpit.radios(), [[false, true], [false, true]]);
        cockpit.say([yes, yes]);
        assert_eq!(cockpit.radios(), [[true, true], [true, true]]);
        cockpit.say([no, no]);
        assert_eq!(cockpit.radios(), [[false; 2]; 2]);
        // Of a radio of which nothing is said the other one says enough.
        cockpit.say([yes, None]);
        assert_eq!(cockpit.panel().talks_on(), [true, false]);
        cockpit.say([None, yes]);
        assert_eq!(cockpit.panel().talks_on(), [false, true]);
        cockpit.say([no, None]);
        assert_eq!(cockpit.panel().talks_on(), [false, true]);
    }
}

/// After an event the simulator may be elsewhere, and what it says of its panel is news.
#[test]
fn after_an_event_nobody_holds_a_key_and_the_simulator_is_heard_anew() {
    for what in [Happening::Rewind, Happening::ClockSet] {
        for mut cockpit in Cockpit::each() {
            cockpit.say([Some(false), Some(true)]);
            cockpit.go(&[Hand::Press(Key::Talk(FIRST)), Hand::Talk(Seat::Pilot)]);
            assert_eq!(cockpit.light(TALKS[0]), FLASHES);
            let event = cockpit.events.happen(cockpit.now, Of::Deck, what);
            cockpit.deck.hear(&event).unwrap();
            cockpit.say([None, None]);
            assert_eq!(cockpit.light(TALKS[0]), WHITE);
            // The key that was held before is not together with this one.
            cockpit.go(&[Hand::Press(Key::Talk(SECOND))]);
            assert_eq!(cockpit.panel().talks_on(), [false, true]);
            cockpit.press(Key::Talk(FIRST));
            cockpit.say([Some(false), Some(true)]);
            assert_eq!(cockpit.panel().talks_on(), [false, true]);
        }
    }
}
