// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

/// One in which the small and the large ring were turned so, one after the other.
fn turned(ways: &[(i8, i8)]) -> FlightId {
    let mut id = FlightId::default();
    for (small, large) in ways {
        id.turn(*small);
        id.go(*large);
    }
    id
}

fn entered(id: &FlightId) -> (&str, usize) {
    let entry = id.entry.as_ref().unwrap();
    (entry.letters.all(), entry.place)
}

/// [2: CNS-140 normal] [2: PFD-263]
#[test]
fn the_small_ring_chooses_a_letter_and_the_large_one_goes_to_the_next() {
    let mut id = turned(&[(14, 1), (28, 1), (29, 1), (30, 1), (16, 1), (3, 0)]);
    assert_eq!(entered(&id), ("N123PC ", 5));
    assert_eq!(id.letters.written(), "", "nothing before it is confirmed");
    id.enter();
    assert_eq!((id.letters.written(), id.entry), ("N123PC", None));
    // The next entry begins with the first letter of it.
    id.turn(1);
    assert_eq!(entered(&id), ("O123PC ", 0));
}

/// [2: PFD-263]
#[test]
fn the_letters_go_round_and_no_click_begins_no_entry() {
    for (clicks, letters) in [
        (-1, "9      "),
        (36, "9      "),
        (38, "A      "),
        (-37, "       "),
    ] {
        assert_eq!(entered(&turned(&[(clicks, 0)])), (letters, 0));
    }
    assert_eq!(turned(&[(0, 0)]), FlightId::default());
    assert!(!FlightId::default().go(1));
}

/// [2: CNS-140 limit] [2: CNS-142]
#[test]
fn the_cursor_stays_within_the_seven_letters() {
    let mut id = turned(&[(1, 9)]);
    assert_eq!(entered(&id).1, 6);
    assert!(id.go(-1));
    assert_eq!(entered(&id).1, 5);
    id.go(-9);
    assert_eq!(entered(&id), ("A      ", 0));
}

/// [2: CNS-141]
#[test]
fn a_confirmed_one_has_no_blanks() {
    let mut id = turned(&[(1, 2), (2, 4), (3, 0)]);
    assert_eq!(entered(&id), ("A B   C", 6));
    id.enter();
    assert_eq!(id.letters.all(), "ABC    ");
}
