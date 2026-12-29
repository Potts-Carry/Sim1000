// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim1000_avionics::user_points::UserPoints;

use super::*;

/// The stack of the thread, bytes. The first thread of a program has 1,024 KiB on Windows. A build without
/// optimization needs up to 736 of them for a copy of the deck.
const STACK: usize = 800 * 1024;

#[test]
fn a_set_is_made_flown_and_copied_with_a_small_stack() {
    let work = || {
        let mut points = Box::<UserPoints>::default();
        assert!(points.add(UserPoint {
            ident: Ident::new("A").unwrap(),
            at: LatLon::new(1.0, 2.0),
            reference: Reference::Place,
            comment: Comment::EMPTY,
            is_temporary: false,
        }));
        let kept = Rc::new(Lasting::default());
        kept.points.set(Some(points));
        let mut set = Set::switched_on(Rc::clone(&kept));
        run_engine(&mut set, 20, 2_300.0);
        let mut back = set.clone();
        run_engine(&mut set, 40, 2_300.0);
        run_engine(&mut back, 40, 2_300.0);
        assert_eq!(next_names(&kept), ["A"]);
    };
    let thread = std::thread::Builder::new().stack_size(STACK);
    thread.spawn(work).unwrap().join().unwrap();
}
