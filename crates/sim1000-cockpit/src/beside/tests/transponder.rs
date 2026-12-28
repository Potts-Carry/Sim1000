// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::transponder::{Code, Mode};

use super::*;

/// The slots of the keys on the flight display: the level of the transponder, and three keys in it.
const XPDR: u8 = 8;
const STANDBY: u8 = 3;
const VISUAL: u8 = 7;
const IDENTIFY: u8 = 9;

/// What a transponder says that never does what it is asked for.
struct Set([Message<readings::Transponder>; 1]);

impl Observation for Set {
    fn readings(&self) -> Readings<'_> {
        Readings {
            transponders: &self.0,
            ..Readings::NONE
        }
    }
}

/// Goes on by a frame of so many milliseconds, and says what was asked for in it.
fn frame(beside: &mut Beside<Set>, millis: u64) -> Vec<Squawk> {
    let turn = |pacer: &mut Pacer, _: &mut Events| {
        let steps = pacer.frame(Duration::from_millis(millis));
        let transponder = readings::Transponder {
            code: Code::new(0o4521).map_or_else(Reading::no_data, Reading::told),
            mode: Reading::told(Mode::Altitude),
            ..readings::Transponder::default()
        };
        let at = steps.clone().last();
        let set = |at| Set([Message::measured(at, UnitKind::Transponder, 1, transponder)]);
        Turn {
            clock_set: None,
            is_new_flight: false,
            steps,
            seen: at.map(set),
            changes: Vec::new(),
        }
    };
    beside.go_on(turn).unwrap();
    beside.squawks().to_vec()
}

fn press(beside: &mut Beside<Set>, slot: u8) {
    let act = Act::Softkey(slot);
    beside.take(Hand {
        on: Display::Flight,
        act,
    });
}

/// Whatever the length of a frame, it is asked once, and a turn without a step asks for nothing.
#[test]
fn what_the_deck_asks_of_the_transponder_is_told_in_one_turn() {
    for millis in [20, 40, 250] {
        let mut beside = Beside::new();
        assert_eq!(frame(&mut beside, 20), []);
        for slot in [XPDR, STANDBY, VISUAL] {
            press(&mut beside, slot);
        }
        let asked = frame(&mut beside, millis);
        let [asked] = asked.as_slice() else {
            panic!("{asked:?}");
        };
        assert_eq!(asked.code, Some(Code::VISUAL), "{millis}");
        assert_eq!(asked.mode, Some(Mode::Standby), "{millis}");
        assert!(!asked.ident);
        assert_eq!(frame(&mut beside, 0), []);
        assert_eq!(frame(&mut beside, millis), []);
    }
}

#[test]
fn an_identification_is_told_once() {
    let mut beside = Beside::new();
    frame(&mut beside, 20);
    press(&mut beside, XPDR);
    press(&mut beside, IDENTIFY);
    let asked: Vec<_> = (0..60).flat_map(|_| frame(&mut beside, 20)).collect();
    let [asked] = asked.as_slice() else {
        panic!("{asked:?}");
    };
    assert!(asked.ident && asked.code.is_none() && asked.mode.is_none());
}

#[test]
fn a_step_that_is_refused_asks_for_nothing_again() {
    let mut beside = Beside::new();
    frame(&mut beside, 20);
    press(&mut beside, XPDR);
    press(&mut beside, IDENTIFY);
    assert_eq!(frame(&mut beside, 20).len(), 1);
    let turn = |_: &mut Pacer, _: &mut Events| Turn {
        clock_set: None,
        is_new_flight: false,
        steps: Pacer::new(0).frame(Duration::from_millis(20)),
        seen: None,
        changes: Vec::new(),
    };
    assert!(beside.go_on(turn).is_err());
    assert_eq!(beside.squawks(), []);
}

/// What was pressed in the flight before sets nothing in this one.
#[test]
fn a_hand_that_waits_sets_no_transponder_in_another_flight() {
    let mut beside = Beside::new();
    frame(&mut beside, 20);
    for slot in [XPDR, STANDBY, IDENTIFY] {
        press(&mut beside, slot);
    }
    let turn = |pacer: &mut Pacer, events: &mut Events| Turn {
        clock_set: Some(pacer.set_clock(0, events)),
        is_new_flight: false,
        steps: pacer.frame(Duration::ZERO),
        seen: None,
        changes: Vec::new(),
    };
    beside.go_on(turn).unwrap();
    assert_eq!(beside.squawks(), []);
    for _ in 0..60 {
        assert_eq!(frame(&mut beside, 20), []);
    }
}
