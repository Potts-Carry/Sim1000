// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use sim1000_avionics::user_points::{Comment, Reference, UserPoint, UserPoints};

use super::*;

/// The stack of the thread, bytes. The first thread of a program has 1,024 KiB on Windows. A build without
/// optimization needs up to 736 of them for a copy of the deck.
const STACK: usize = 800 * 1024;

#[test]
fn the_deck_is_made_and_flown_with_a_small_stack() {
    let work = || {
        let (beside, now) = flying();
        let mut points = Box::<UserPoints>::default();
        assert!(points.add(UserPoint {
            ident: Ident::new("A").unwrap(),
            at: LatLon::new(1.0, 2.0),
            reference: Reference::Place,
            comment: Comment::EMPTY,
            is_temporary: false,
        }));
        let mut beside = beside.with_user_points(&points);
        set(&mut beside, now + 20_000);
        assert!(beside.left().is_some());
        assert_eq!(beside.deck.user_points().all(), points.all());
    };
    let thread = std::thread::Builder::new().stack_size(STACK);
    thread.spawn(work).unwrap().join().unwrap();
}
