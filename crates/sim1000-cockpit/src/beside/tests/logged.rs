// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the deck writes down beside a simulator.

use super::*;
use crate::logged::{MOST_LINES, NewFile};

/// Goes on for so many seconds.
fn go(beside: &mut Beside<Seen>, micros: &mut u64, seconds: u64) {
    for _ in 0..seconds * 60 {
        *micros += FRAME;
        hear(beside, *micros, FRAME);
    }
}

/// The lines after so many seconds more.
fn after(beside: &mut Beside<Seen>, micros: &mut u64, seconds: u64) -> Vec<LoggedLine> {
    go(beside, micros, seconds);
    beside.logged().collect()
}

/// [2: ADD-229, ADD-231]
#[test]
fn what_the_deck_writes_is_there_for_a_host_with_a_card() {
    let (mut beside, mut micros) = flying();
    assert_eq!(after(&mut beside, &mut micros, 3), []);
    beside.put_card(true);
    let lines = after(&mut beside, &mut micros, 5);
    assert!((4..=5).contains(&lines.len()), "{lines:?}");
    let begins: Vec<_> = lines.iter().map(|line| line.begins.is_some()).collect();
    assert!(begins[0] && !begins[1..].contains(&true), "{begins:?}");
    // Each cell stands under its name.
    let NewFile { name, head } = lines[0].begins.clone().unwrap();
    assert!(
        name.starts_with("log_2") && name.ends_with("_.csv"),
        "{name}"
    );
    let columns = head.split(',').count();
    for line in &lines {
        assert_eq!(line.line.split(',').count(), columns);
    }
    // What is taken once is not there again.
    assert_eq!(beside.logged().count(), 0);
    beside.put_card(false);
    assert_eq!(after(&mut beside, &mut micros, 3), []);
}

/// A turn that catches up on seconds has a line for each of them.
///
/// [2: ADD-229 limit]
#[test]
fn a_long_turn_leaves_out_no_line() {
    let (mut beside, mut micros) = flying();
    beside.put_card(true);
    after(&mut beside, &mut micros, 2);
    for _ in 0..3 {
        micros += 900_000;
        hear(&mut beside, micros, 900_000);
    }
    let lines = beside.logged().count();
    assert!((2..=3).contains(&lines), "{lines}");
}

/// A host that has a card and never takes the lines does not fill the memory with them. What is left are the last ones,
/// and each of them is in a file that begins.
///
/// [2: ADD-229 limit] [2: ADD-231 limit]
#[test]
fn a_host_that_takes_no_line_finds_those_of_the_last_minute() {
    let (mut beside, mut micros) = flying();
    beside.put_card(true);
    go(&mut beside, &mut micros, 70);
    // A second file, for which there is only room when the first lines go.
    beside.put_card(false);
    go(&mut beside, &mut micros, 2);
    beside.put_card(true);
    let lines = after(&mut beside, &mut micros, 10);
    assert_eq!(lines.len(), MOST_LINES);
    let begins = lines.iter().map(|line| line.begins.is_some());
    let begins: Vec<_> = begins.enumerate().filter(|(_, begins)| *begins).collect();
    assert_eq!(begins.len(), 2, "{begins:?}");
    assert_eq!(begins[0].0, 0);
    assert!((50..=51).contains(&begins[1].0), "{begins:?}");
}
