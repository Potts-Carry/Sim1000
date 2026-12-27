// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

/// The stack of the thread, bytes: half of what the first thread of a program has on Windows. In a build
/// without optimization two copies of the deck lie on it while an empty one is made.
const STACK: usize = 512 * 1024;

#[test]
fn the_deck_is_made_and_flown_with_a_small_stack() {
    let work = || {
        let (beside, now) = flying();
        let mut beside = beside.with_user_points(&Box::default());
        set(&mut beside, now + 20_000);
        assert!(beside.left().is_some());
    };
    let thread = std::thread::Builder::new().stack_size(STACK);
    thread.spawn(work).unwrap().join().unwrap();
}
