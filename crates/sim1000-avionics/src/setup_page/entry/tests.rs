// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::string::String;

use super::*;

const SIGNED: Shape = Shape {
    has_sign: true,
    largest: &[1, 9, 5, 9],
};
const PLAIN: Shape = Shape {
    has_sign: false,
    largest: &[9; 5],
};

fn told(entry: &Entry) -> (String, usize, i32) {
    (entry.letters().collect(), entry.place, entry.number())
}

#[test]
fn it_begins_with_the_number_that_was_set() {
    let of = |number, shape| told(&Entry::of(number, shape));
    assert_eq!(of(Some(-530), SIGNED), ("-0530".into(), 0, -530));
    assert_eq!(of(Some(18_000), PLAIN), ("18000".into(), 0, 18_000));
    assert_eq!(of(None, PLAIN), ("00000".into(), 0, 0));
}

#[test]
fn each_figure_goes_round_by_itself_and_the_cursor_stays_inside() {
    let mut entry = Entry::of(Some(0), SIGNED);
    entry.go(-3);
    entry.turn(1);
    assert_eq!(told(&entry), ("-0000".into(), 0, 0));
    entry.go(1);
    entry.turn(1);
    assert_eq!(told(&entry), ("-1000".into(), 1, -1_000));
    entry.turn(1);
    entry.go(1);
    entry.turn(-1);
    assert_eq!(told(&entry), ("-0900".into(), 2, -900));
    entry.go(1);
    entry.turn(6);
    assert_eq!(told(&entry), ("-0900".into(), 3, -900));
    entry.go(9);
    entry.turn(13);
    assert_eq!(told(&entry), ("-0903".into(), 4, -903));
    // The sign changes with each click.
    entry.go(-9);
    entry.turn(2);
    assert_eq!(entry.number(), -903);
    entry.turn(-3);
    assert_eq!(told(&entry), ("+0903".into(), 0, 903));
}
