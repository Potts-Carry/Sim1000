// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::vec::Vec;

use cockpit_link::{Direction, Key, Ring, TwoRings};

use super::*;

const STICK: Control = Control::Key(Key::Stick);
const CLEAR: Control = Control::Key(Key::Clear);

/// What was done with the one control that the lines are about; a push that is over at once has its release too.
fn movements(unit: &mut Unit, of: Control, lines: &[&str]) -> Vec<Movement> {
    let mut movements = Vec::new();
    for line in lines {
        if let Heard::Moved(moved) = unit.hear(line) {
            assert_eq!(moved.control, of, "{line}");
            movements.push(moved.movement);
            movements.extend(moved.is_let_go.then_some(Movement::Release));
        }
    }
    movements
}

#[test]
fn a_key_goes_down_and_comes_up() {
    let mut unit = Unit::new();
    let held = movements(&mut unit, CLEAR, &["BTN_CLR=1", "BTN_CLR=0"]);
    assert_eq!(held, [Movement::Press, Movement::Release]);
    // This form knows of no holding.
    let short = movements(&mut unit, CLEAR, &["BTN_CLR"]);
    assert_eq!(short, [Movement::Press, Movement::Release]);
    // It was held before anybody listened.
    assert_eq!(unit.hear("BTN_CLR=0"), Heard::Nothing);
    // The release in between was lost.
    let twice = movements(&mut unit, CLEAR, &["BTN_CLR=1", "BTN_CLR=1", "BTN_CLR=0"]);
    let press = Movement::Press;
    assert_eq!(twice, [press, press, Movement::Release]);
}

#[test]
fn a_ring_turns_by_a_click_with_each_line() {
    let ring = Control::Knob(TwoRings::Pages, Ring::Large);
    let mut unit = Unit::new();
    let lines = ["ENC_FMS_OUTER_UP", "ENC_FMS_OUTER_UP", "ENC_FMS_OUTER_DN"];
    let turned = movements(&mut unit, ring, &lines);
    assert_eq!(turned, [1, 1, -1].map(Movement::Turn));
    // Whether a unit can say it like a key is not known. It is one click then.
    let turned = movements(
        &mut unit,
        ring,
        &["ENC_FMS_OUTER_UP=1", "ENC_FMS_OUTER_UP=0"],
    );
    assert_eq!(turned, [Movement::Turn(1)]);
}

#[test]
fn the_stick_is_in_the_middle_when_its_last_side_is_let_go() {
    let [up, right] = [Direction::Up, Direction::Right].map(Movement::Tilt);
    let of = |lines: &[&str]| movements(&mut Unit::new(), STICK, lines);
    let [up_1, up_0] = ["BTN_PAN_UP=1", "BTN_PAN_UP=0"];
    let [right_1, right_0] = ["BTN_PAN_RIGHT=1", "BTN_PAN_RIGHT=0"];
    assert_eq!(of(&[up_1, right_1, up_0]), [up, right]);
    assert_eq!(
        of(&[up_1, right_1, up_0, right_0]),
        [up, right, Movement::Release]
    );
    // The one that is still held counts again.
    assert_eq!(of(&[up_1, right_1, right_0]), [up, right, up]);
    assert_eq!(
        of(&[up_1, right_1, right_0, up_0]),
        [up, right, up, Movement::Release]
    );
}

#[test]
fn what_is_not_known_is_said_to_be_so() {
    let mut unit = Unit::new();
    for line in [
        "BTN_NONE",
        "BTN_ENT=2",
        "BTN_ENT=",
        "btn_ent=1",
        "ENC_HDG_UP=5",
        "BTN_ENT =1",
    ] {
        assert_eq!(unit.hear(line), Heard::Unknown, "{line}");
    }
    for line in ["\\####A#B#1#3.1.9#65/", "", "#", "=1"] {
        assert_eq!(unit.hear(line), Heard::OfItself, "{line}");
    }
}
