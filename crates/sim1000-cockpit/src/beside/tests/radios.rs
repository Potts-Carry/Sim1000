// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the deck asks of the radios beside a simulator.

use super::*;

/// What a radio to talk with has, and nothing else.
struct Tuned([Message<readings::Radio>; 1]);

impl Observation for Tuned {
    fn readings(&self) -> Readings<'_> {
        Readings {
            radios: &self.0,
            ..Readings::NONE
        }
    }
}

/// A deck beside a simulator whose radio always says the same, and how far its clock is.
struct Talking(Beside<Tuned>, u64);

impl Talking {
    fn new() -> Self {
        let mut talking = Self(Beside::new(), 0);
        talking.go_on(Some(0));
        talking.go_on(None);
        talking
    }

    /// Goes on by one step, or sets the clock.
    fn go_on(&mut self, set: Option<u64>) {
        self.frame(set, 20);
    }

    /// Goes on by a frame of so many milliseconds, or sets the clock.
    fn frame(&mut self, set: Option<u64>, millis: u64) {
        self.1 = set.unwrap_or(self.1 + millis * 1_000);
        let micros = self.1;
        let turn = |pacer: &mut Pacer, events: &mut Events| {
            let clock_set = set.map(|micros| pacer.set_clock(micros, events));
            let on = if set.is_none() { millis } else { 0 };
            let is = |khz| Reading::measured(khz, Range::new(118_000.0, 137_000.0).unwrap());
            let radio = readings::Radio {
                active: is(118_000.0),
                standby: is(121_800.0),
                volume: Reading::measured(50.0, Range::new(0.0, 100.0).unwrap()),
                ..readings::Radio::default()
            };
            let seen = pacer.time_of(micros);
            Turn {
                clock_set,
                is_new_flight: false,
                steps: pacer.frame(Duration::from_millis(on)),
                seen: seen.map(|at| Tuned([Message::measured(at, UnitKind::Com, 1, radio)])),
                changes: Vec::new(),
            }
        };
        self.0.go_on(turn).unwrap();
    }

    fn work(&mut self, does: tuning::Hand) {
        let on = Display::Flight;
        let act = Act::Radios(does);
        self.0.take(Hand { on, act });
    }

    /// How often a radio is asked for something in the next four seconds.
    fn asks(&mut self) -> usize {
        let turns = (0..200).map(|_| {
            self.go_on(None);
            self.0.asks().len()
        });
        turns.sum()
    }
}

const UP: tuning::Hand = tuning::Hand::Large(tuning::Kind::Com, 1);
const PRESS: tuning::Hand = tuning::Hand::Press(tuning::Kind::Com);
const RELEASE: tuning::Hand = tuning::Hand::Release(tuning::Kind::Com);

#[test]
fn what_the_deck_asks_of_a_radio_is_told_in_one_turn() {
    let mut talking = Talking::new();
    assert_eq!(talking.asks(), 0);
    talking.work(UP);
    assert_eq!(talking.asks(), 1);
    // A turn too short for a step has nothing to tell, also when the one before it had.
    talking.work(UP);
    talking.work(tuning::Hand::Volume(tuning::Kind::Com, 1));
    talking.go_on(None);
    assert_eq!(talking.0.asks().len(), 1);
    assert_eq!(talking.0.listens().len(), 1);
    let turn = |pacer: &mut Pacer, _: &mut Events| Turn {
        clock_set: None,
        is_new_flight: false,
        steps: pacer.frame(Duration::ZERO),
        seen: None,
        changes: Vec::new(),
    };
    talking.0.go_on(turn).unwrap();
    assert_eq!(talking.0.asks(), []);
    assert_eq!(talking.0.listens(), []);
    talking.go_on(None);
    assert_eq!(talking.0.listens(), []);
}

/// Where a simulator draws few pictures there are several steps in a turn, and a click counts as well.
#[test]
fn a_click_counts_however_long_a_frame_is() {
    for millis in [10, 20, 40, 100, 250] {
        let mut talking = Talking::new();
        talking.work(UP);
        let asked = (0..4).map(|_| {
            talking.frame(None, millis);
            talking.0.asks().len()
        });
        assert_eq!(asked.sum::<usize>(), 1, "{millis}");
    }
}

#[test]
fn a_hand_on_a_radio_does_not_reach_into_another_flight() {
    let mut talking = Talking::new();
    talking.work(UP);
    talking.work(PRESS);
    talking.go_on(Some(0));
    assert_eq!(talking.asks(), 0);
}

#[test]
fn a_cockpit_that_ends_lets_its_keys_go() {
    let mut talking = Talking::new();
    talking.work(PRESS);
    assert_eq!(talking.asks(), 1, "it is held");
    talking.work(PRESS);
    talking.0.leave(Display::Flight);
    assert_eq!(talking.asks(), 0);
}

#[test]
fn leaving_one_display_keeps_keys_held_on_the_other() {
    let mut talking = Talking::new();
    let on = Display::MultiFunction;
    talking.0.take(Hand {
        on,
        act: Act::Radios(PRESS),
    });
    talking.go_on(None);
    talking.0.leave(Display::Flight);
    talking.go_on(None);
    talking.0.take(Hand {
        on,
        act: Act::Radios(RELEASE),
    });
    talking.go_on(None);
    let [asked] = talking.0.asks() else {
        panic!("{:?}", talking.0.asks());
    };
    assert!(asked.standby.is_some(), "right key stayed held");

    talking.0.take(Hand {
        on,
        act: Act::Radios(PRESS),
    });
    talking.0.leave(on);
    assert_eq!(talking.asks(), 0);
}

/// However much there was to do in one step, a key is not held for ever.
#[test]
fn there_is_room_left_for_the_release_of_a_key() {
    let mut talking = Talking::new();
    for _ in 0..64 {
        talking.work(PRESS);
    }
    talking.work(RELEASE);
    talking.go_on(None);
    let [asked] = talking.0.asks() else {
        panic!("{:?}", talking.0.asks());
    };
    assert!(asked.standby.is_some(), "a transfer and no emergency");
    assert_eq!(talking.asks(), 0);
}
